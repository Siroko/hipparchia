use ratatui::layout::Rect;

/// Deletes all Kitty graphics placements/images cleanly (quiet mode `q=2`).
pub const KITTY_CLEAR_SEQ: &str = "\x1b_Ga=d,d=a,q=2\x1b\\";

const KITTY_CHUNK_SIZE: usize = 4096;
const KITTY_IMAGE_ID: u32 = 1;

/// Encodes an RGBA8 frame as a chunked Kitty Graphics Protocol APC sequence
/// (`f=24` RGB24, fixed image ID reuse `i=1`, quiet `q=2`, scaled to `target` cells).
pub fn encode_kitty_frame(rgba: &[u8], width: u32, height: u32, target: Rect) -> String {
    if width == 0 || height == 0 || target.width == 0 || target.height == 0 {
        return String::new();
    }
    let expected = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(4);
    if rgba.len() < expected {
        return String::new();
    }

    let mut rgb = Vec::with_capacity((width * height * 3) as usize);
    for px in rgba[..expected].as_chunks::<4>().0 {
        rgb.push(px[0]);
        rgb.push(px[1]);
        rgb.push(px[2]);
    }

    let encoded = base64_encode(&rgb);
    let mut out = String::with_capacity(encoded.len() + 256);

    // Move cursor to top-left of target placement (1-based ANSI coordinates).
    out.push_str(&format!("\x1b[{};{}H", target.y + 1, target.x + 1));

    let chunks: Vec<&str> = encoded
        .as_bytes()
        .chunks(KITTY_CHUNK_SIZE)
        .map(|c| std::str::from_utf8(c).expect("base64 is ascii"))
        .collect();

    for (idx, chunk) in chunks.iter().enumerate() {
        let more = usize::from(idx + 1 < chunks.len());
        if idx == 0 {
            out.push_str(&format!(
                "\x1b_Ga=T,f=24,s={width},v={height},c={},r={},i={KITTY_IMAGE_ID},q=2,m={more};{chunk}\x1b\\",
                target.width, target.height
            ));
        } else {
            out.push_str(&format!("\x1b_Gm={more};{chunk}\x1b\\"));
        }
    }

    out
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let mut i = 0;
    while i + 3 <= input.len() {
        let n = (u32::from(input[i]) << 16)
            | (u32::from(input[i + 1]) << 8)
            | u32::from(input[i + 2]);
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(TABLE[((n >> 6) & 63) as usize] as char);
        out.push(TABLE[(n & 63) as usize] as char);
        i += 3;
    }
    let rem = input.len() - i;
    if rem == 1 {
        let n = u32::from(input[i]) << 16;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push('=');
        out.push('=');
    } else if rem == 2 {
        let n = (u32::from(input[i]) << 16) | (u32::from(input[i + 1]) << 8);
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(TABLE[((n >> 6) & 63) as usize] as char);
        out.push('=');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_rfc4648_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn encodes_chunked_kitty_apc_for_128x128() {
        let rgba = vec![128u8; 128 * 128 * 4];
        let seq = encode_kitty_frame(&rgba, 128, 128, Rect::new(5, 2, 32, 16));
        assert!(seq.starts_with("\x1b[3;6H\x1b_Ga=T,f=24,s=128,v=128,c=32,r=16,i=1,q=2,m=1;"));
        assert!(seq.ends_with("\x1b\\"));
        assert!(seq.contains("\x1b_Gm=0;"));
    }
}
