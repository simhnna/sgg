document.addEventListener("DOMContentLoaded", () => {
    document.querySelectorAll(".gallery-img").forEach(img => {
        const reveal = () => img.classList.add("loaded");
        if (img.complete && img.naturalWidth > 0) {
            reveal();
        } else {
            img.addEventListener("load", reveal, { once: true });
        }
    });
});
