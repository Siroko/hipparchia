//! Math helpers, Processing-style free functions. They are re-exported at the
//! crate root and in [`crate::prelude`], so sketches can call them directly.
//! Angles are in radians, matching [`Context::rotate`](crate::Context::rotate).

/// Sine of `x` radians.
pub fn sin(x: f32) -> f32 {
    x.sin()
}

/// Cosine of `x` radians.
pub fn cos(x: f32) -> f32 {
    x.cos()
}

/// Tangent of `x` radians.
pub fn tan(x: f32) -> f32 {
    x.tan()
}

/// Linearly remap `value` from the range `[from_min, from_max]` into
/// `[to_min, to_max]`. The result is **not** clamped to the target range.
///
/// `map(5, 0, 10, 0, 100) == 50`
pub fn map(value: f32, from_min: f32, from_max: f32, to_min: f32, to_max: f32) -> f32 {
    to_min + (value - from_min) * (to_max - to_min) / (from_max - from_min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, PI};

    #[test]
    fn trig_basics() {
        assert_eq!(sin(0.0), 0.0);
        assert_eq!(cos(0.0), 1.0);
        assert_eq!(tan(0.0), 0.0);
        assert!((sin(FRAC_PI_2) - 1.0).abs() < 1e-6);
        assert!((cos(PI) + 1.0).abs() < 1e-6);
    }

    #[test]
    fn map_remaps_linearly() {
        assert_eq!(map(5.0, 0.0, 10.0, 0.0, 100.0), 50.0);
        assert_eq!(map(0.0, 0.0, 10.0, 10.0, 0.0), 10.0); // inverted target range
        assert_eq!(map(10.0, 0.0, 10.0, 0.0, 100.0), 100.0);
    }

    #[test]
    fn map_does_not_clamp() {
        assert_eq!(map(20.0, 0.0, 10.0, 0.0, 100.0), 200.0);
    }
}
