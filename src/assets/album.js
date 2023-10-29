document.addEventListener("DOMContentLoaded", function() {
  const imageObserver = new IntersectionObserver((entries, imgObserver) => {
      entries.forEach((entry) => {
          if (entry.isIntersecting) {
              const lazyImage = entry.target
              lazyImage.src = lazyImage.dataset.src
              lazyImage.classList.remove("lazy");
              imgObserver.unobserve(lazyImage);
          }
      })  
  }, {rootMargin: '1600px 0px 1200px 0px'});
  const arr = document.querySelectorAll('img.lazy')
  arr.forEach((v) => {
      imageObserver.observe(v);
  })
})