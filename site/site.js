(function () {
  var nav = document.getElementById("top");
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

  var heroPlane = document.querySelector(".hero__plane");
  if (heroPlane) {
    var heroImg = heroPlane.querySelector("img");
    if (!heroImg) {
      heroPlane.classList.add("is-empty");
    } else {
      var heroFail = function () {
        heroImg.remove();
        heroPlane.classList.add("is-empty");
      };
      if (heroImg.complete) {
        if (heroImg.naturalWidth === 0) {
          heroFail();
        }
      } else {
        heroImg.addEventListener("error", heroFail);
      }
    }
  }

  var reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var nodes = document.querySelectorAll(".reveal");
  if (reduce || !("IntersectionObserver" in window)) {
    nodes.forEach(function (el) {
      el.classList.add("is-in");
    });
    return;
  }
  var io = new IntersectionObserver(
    function (entries) {
      entries.forEach(function (entry) {
        if (entry.isIntersecting) {
          entry.target.classList.add("is-in");
          io.unobserve(entry.target);
        }
      });
    },
    { rootMargin: "0px 0px -8% 0px", threshold: 0.12 }
  );
  nodes.forEach(function (el) {
    io.observe(el);
  });
})();
