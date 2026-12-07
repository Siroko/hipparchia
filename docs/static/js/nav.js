// Mobile nav overlay (128kb.eu pattern): the Menu button toggles a class on
// <body> that slides the overlay in from the left; the full-screen "silk"
// backdrop or a scroll closes it.
document.addEventListener('DOMContentLoaded', function () {
  var trigger = document.getElementById('nav-trigger');
  var silk = document.getElementById('nav-silk');
  if (!trigger) return;
  trigger.addEventListener('click', function () {
    document.body.classList.toggle('nav-open');
  });
  if (silk) {
    silk.addEventListener('click', function () {
      document.body.classList.remove('nav-open');
    });
  }
  window.addEventListener('scroll', function () {
    document.body.classList.remove('nav-open');
  });
});
