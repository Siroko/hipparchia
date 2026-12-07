// Live filter for the reference sidebar: hides non-matching <li> and empty
// category groups while typing.
(function () {
  var input = document.getElementById('ref-filter');
  if (!input) return;
  var groups = Array.prototype.slice.call(document.querySelectorAll('aside.ref-sidebar .ref-group'));
  input.addEventListener('input', function () {
    var q = input.value.trim().toLowerCase();
    groups.forEach(function (group) {
      var visible = 0;
      Array.prototype.forEach.call(group.querySelectorAll('li'), function (li) {
        var hit = li.textContent.toLowerCase().indexOf(q) !== -1;
        li.style.display = hit ? '' : 'none';
        if (hit) visible++;
      });
      group.style.display = visible ? '' : 'none';
    });
  });
})();
