(function () {
  "use strict";

  /**
   * Best-effort client-side OS detection. Never throws — if the signals
   * are missing or inconclusive, returns null and no card is highlighted.
   */
  function detectOS() {
    try {
      var ua = (window.navigator && window.navigator.userAgent) || "";
      var platform = (window.navigator && window.navigator.platform) || "";
      var maxTouch = (window.navigator && window.navigator.maxTouchPoints) || 0;
      var signal = (ua + " " + platform).toLowerCase();

      if (!signal.trim()) return null;

      // iOS devices first: iPhone/iPad/iPod UAs contain "like Mac OS X",
      // which would otherwise false-positive as a macOS desktop.
      if (/iphone|ipad|ipod/.test(signal)) return null;

      // Android UAs contain "Linux" — check it before the generic Linux match.
      if (/android/.test(signal)) return null;

      // iPadOS 13+ reports a plain "Macintosh" UA with no "iPad" token;
      // a touch-capable "Mac" is actually an iPad, not a real desktop Mac.
      if (/macintosh/.test(signal) && maxTouch > 1) return null;

      if (/mac|darwin/.test(signal)) return "macos";
      if (/win/.test(signal)) return "windows";
      if (/linux|x11|bsd/.test(signal)) return "linux";

      return null;
    } catch (err) {
      return null;
    }
  }

  function highlightRecommendedCard() {
    var os = detectOS();
    if (!os) return;

    var card = document.querySelector('.download-card[data-os="' + os + '"]');
    if (!card) return;

    card.classList.add("is-recommended");

    // The capture-corner brackets live in the unclipped wrapper around the
    // card (so a card's own border-radius never clips them); mark it too.
    var frame = card.closest(".capture-frame");
    if (frame) frame.classList.add("is-recommended");

    var badge = card.querySelector(".badge");
    if (badge) badge.hidden = false;

    // Give the recommended card a solid, higher-affordance button; the
    // others keep the outlined style. Done in JS because only one card
    // (or none) should ever read as the primary action.
    var cardBtn = card.querySelector(".download-card__btn");
    if (cardBtn) {
      cardBtn.classList.remove("btn--ghost");
      cardBtn.classList.add("btn--primary");
    }
  }

  /**
   * Copy-to-clipboard for code blocks. Falls back silently to a visible
   * "select the text" affordance if the Clipboard API is unavailable.
   */
  function setUpCopyButtons() {
    var buttons = document.querySelectorAll(".copy-btn");

    buttons.forEach(function (btn) {
      // Captured once, outside the click handler, so a rapid second click
      // (before the first click's state has reverted) can never read the
      // button's current "Copied" label back in as if it were the original.
      var originalLabel = btn.textContent;
      var resetTimer = null;
      btn.setAttribute("aria-live", "polite");

      btn.addEventListener("click", function () {
        var block = btn.closest(".code-block, .cmd-row");
        if (!block) return;
        var codeEl = block.querySelector("code");
        if (!codeEl) return;

        var text = codeEl.textContent.replace(/\n+$/, "");

        if (resetTimer) {
          window.clearTimeout(resetTimer);
          resetTimer = null;
        }

        copyText(text).then(function (ok) {
          btn.textContent = ok ? "Copied" : "Press ⌘/Ctrl+C";
          btn.classList.toggle("is-copied", ok);
          resetTimer = window.setTimeout(function () {
            btn.textContent = originalLabel;
            btn.classList.remove("is-copied");
            resetTimer = null;
          }, 1600);
        });
      });
    });
  }

  function copyText(text) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      return navigator.clipboard.writeText(text).then(
        function () { return true; },
        function () { return false; }
      );
    }

    // Legacy fallback — no external dependency, works offline.
    try {
      var textarea = document.createElement("textarea");
      textarea.value = text;
      textarea.style.position = "fixed";
      textarea.style.opacity = "0";
      document.body.appendChild(textarea);
      textarea.select();
      var ok = document.execCommand("copy");
      document.body.removeChild(textarea);
      return Promise.resolve(ok);
    } catch (err) {
      return Promise.resolve(false);
    }
  }

  function init() {
    highlightRecommendedCard();
    setUpCopyButtons();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
