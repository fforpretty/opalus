(function () {
  document.documentElement.classList.add("js");

  var nav = document.querySelector(".nav");
  if (nav) {
    var onScroll = function () {
      nav.classList.toggle("is-scrolled", window.scrollY > 8);
    };
    onScroll();
    window.addEventListener("scroll", onScroll, { passive: true });
  }

  document.querySelectorAll(".shot").forEach(function (box) {
    var img = box.querySelector("img");
    if (!img) {
      return;
    }
    var markReady = function () {
      box.classList.add("is-ready");
    };
    if (img.complete && img.naturalWidth > 0) {
      markReady();
    } else {
      img.addEventListener("load", markReady);
      img.addEventListener("error", function () {
        img.remove();
      });
    }
  });

  var nodes = document.querySelectorAll(".reveal");
  var markIn = function (el) {
    el.classList.add("is-in");
  };
  var revealAll = function () {
    nodes.forEach(markIn);
  };

  var reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (reduce || !("IntersectionObserver" in window)) {
    revealAll();
    return;
  }

  var io = new IntersectionObserver(
    function (entries) {
      entries.forEach(function (entry) {
        if (entry.isIntersecting) {
          markIn(entry.target);
          io.unobserve(entry.target);
        }
      });
    },
    { rootMargin: "0px 0px -8% 0px", threshold: 0.08 }
  );
  nodes.forEach(function (el) {
    io.observe(el);
  });

  // Safety net: never leave content invisible if IO misses (tall hero / odd viewports)
  window.setTimeout(revealAll, 1800);
})();
