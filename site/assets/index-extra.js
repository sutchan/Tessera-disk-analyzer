(function () {
  var strings = window.__TESSERA;
  var EN = strings.EN;
  var UI = strings.UI;
    var root = document.documentElement;
    var currentLang = root.dataset.lang === 'en' ? 'en' : 'zh';
    var LANG_KEY = 'tessera-lang';
    var langToggle = document.getElementById('lang-toggle');
    var langLabel = document.getElementById('lang-label');
    function t(key) {
      return (UI[currentLang] && UI[currentLang][key]) || UI.zh[key] || key;
    }
    document.querySelectorAll('[data-i18n]').forEach(function (el) {
      el.__zhText = el.textContent;
    });
    document.querySelectorAll('[data-i18n-html]').forEach(function (el) {
      el.__zhHtml = el.innerHTML;
    });
    document.querySelectorAll('[data-i18n-aria-label]').forEach(function (el) {
      el.__zhAriaLabel = el.getAttribute('aria-label');
    });
    document.querySelectorAll('[data-i18n-alt]').forEach(function (el) {
      el.__zhAlt = el.getAttribute('alt');
    });
    document.querySelectorAll('[data-i18n-caption]').forEach(function (el) {
      el.__zhCaption = el.getAttribute('data-caption');
    });
    document.querySelectorAll('[data-i18n-content]').forEach(function (el) {
      el.__zhContent = el.getAttribute('content');
    });
    function applyTranslations() {
      var en = currentLang === 'en';
      document.querySelectorAll('[data-i18n]').forEach(function (el) {
        var key = el.getAttribute('data-i18n');
        el.textContent = en ? (EN[key] || el.__zhText) : el.__zhText;
      });
      document.querySelectorAll('[data-i18n-html]').forEach(function (el) {
        var key = el.getAttribute('data-i18n-html');
        el.innerHTML = en ? (EN[key] || el.__zhHtml) : el.__zhHtml;
      });
      document.querySelectorAll('[data-i18n-aria-label]').forEach(function (el) {
        var key = el.getAttribute('data-i18n-aria-label');
        el.setAttribute('aria-label', en ? (EN[key] || el.__zhAriaLabel) : el.__zhAriaLabel);
      });
      document.querySelectorAll('[data-i18n-alt]').forEach(function (el) {
        var key = el.getAttribute('data-i18n-alt');
        el.setAttribute('alt', en ? (EN[key] || el.__zhAlt) : el.__zhAlt);
      });
      document.querySelectorAll('[data-i18n-caption]').forEach(function (el) {
        var key = el.getAttribute('data-i18n-caption');
        el.setAttribute('data-caption', en ? (EN[key] || el.__zhCaption) : el.__zhCaption);
      });
      document.querySelectorAll('[data-i18n-content]').forEach(function (el) {
        var key = el.getAttribute('data-i18n-content');
        el.setAttribute('content', en ? (EN[key] || el.__zhContent) : el.__zhContent);
      });
    }
    function syncLangToggle() {
      var targetEnglish = currentLang === 'zh';
      langLabel.textContent = targetEnglish ? 'EN' : '中文';
      var label = targetEnglish ? '切换到英文' : 'Switch to Chinese';
      langToggle.setAttribute('aria-label', label);
      langToggle.title = label;
    }
    function updateLangUrl(lang) {
      try {
        var url = new URL(window.location.href);
        if (lang === 'en') url.searchParams.set('lang', 'en');
        else url.searchParams.delete('lang');
        window.history.replaceState(null, '', url.pathname + url.search + url.hash);
      } catch (err) { /* file:// 或不支持历史 API 时仅保留 localStorage */ }
    }
    function setLanguage(lang, persist) {
      currentLang = lang === 'en' ? 'en' : 'zh';
      root.lang = currentLang === 'en' ? 'en' : 'zh-CN';
      root.dataset.lang = currentLang;
      applyTranslations();
      if (persist) {
        try { localStorage.setItem(LANG_KEY, currentLang); } catch (err) { /* 忽略存储失败 */ }
        updateLangUrl(currentLang);
      }
      syncTheme();
      syncLangToggle();
      if (dialog && dialog.open && lbImage) {
        lbCaption.textContent = lbImage.getAttribute('data-caption') || lbImage.alt || t('preview');
      }
    }
    langToggle.addEventListener('click', function () {
      setLanguage(currentLang === 'en' ? 'zh' : 'en', true);
    });
    var header = document.getElementById('site-header');
    var onScroll = function () {
      header.classList.toggle('scrolled', window.scrollY > 12);
    };
    onScroll();
    window.addEventListener('scroll', onScroll, { passive: true });
    var themeToggle = document.getElementById('theme-toggle');
    var themeMeta = document.querySelector('meta[name="theme-color"]');
    var themeMedia = window.matchMedia ? window.matchMedia('(prefers-color-scheme: light)') : null;
    var THEME_KEY = 'tessera-theme';
    var sessionChoice = storedTheme();
    function storedTheme() {
      try {
        var value = localStorage.getItem(THEME_KEY);
        return (value === 'light' || value === 'dark') ? value : null;
      } catch (err) {
        return null;
      }
    }
    function syncTheme() {
      var dark = root.dataset.theme !== 'light';
      themeToggle.setAttribute('aria-checked', dark ? 'true' : 'false');
      themeToggle.title = dark ? t('themeToLight') : t('themeToDark');
      if (themeMeta) themeMeta.setAttribute('content', dark ? '#080b0a' : '#f5f7f1');
    }
    themeToggle.addEventListener('click', function () {
      var next = root.dataset.theme === 'light' ? 'dark' : 'light';
      root.dataset.theme = next;
      sessionChoice = next;
      try { localStorage.setItem(THEME_KEY, next); } catch (err) { /* 忽略无痕模式下的存储失败 */ }
      syncTheme();
    });
    if (themeMedia) {
      var onSchemeChange = function (event) {
        if (sessionChoice || storedTheme()) return;
        root.dataset.theme = event.matches ? 'light' : 'dark';
        syncTheme();
      };
      if (themeMedia.addEventListener) themeMedia.addEventListener('change', onSchemeChange);
      else if (themeMedia.addListener) themeMedia.addListener(onSchemeChange);
    }
    syncTheme();
    setLanguage(currentLang, false);
    var dialog = document.getElementById('lightbox');
    var lbImage = document.getElementById('lb-image');
    var lbCaption = document.getElementById('lb-caption');
    document.querySelectorAll('.zoomable').forEach(function (img) {
      img.addEventListener('click', function () {
        lbImage.src = img.currentSrc || img.src;
        lbImage.alt = img.alt || '';
        lbCaption.textContent = img.getAttribute('data-caption') || img.alt || t('preview');
        if (typeof dialog.showModal === 'function') dialog.showModal();
        else window.open(img.src, '_blank', 'noopener');
      });
    });
    function closeLightbox() { if (dialog.open) dialog.close(); }
    dialog.querySelector('.lb-close').addEventListener('click', closeLightbox);
    dialog.addEventListener('click', function (e) { if (e.target === dialog) closeLightbox(); });
    var toast = document.getElementById('toast');
    var toastTimer;
    function showToast(text) {
      toast.textContent = text || t('copied');
      toast.classList.add('show');
      clearTimeout(toastTimer);
      toastTimer = setTimeout(function () { toast.classList.remove('show'); }, 1600);
    }
    function copyText(text) {
      if (navigator.clipboard && window.isSecureContext) {
        return navigator.clipboard.writeText(text);
      }
      return new Promise(function (resolve, reject) {
        var area = document.createElement('textarea');
        area.value = text;
        area.style.position = 'fixed';
        area.style.opacity = '0';
        document.body.appendChild(area);
        area.select();
        try { document.execCommand('copy') ? resolve() : reject(); }
        catch (err) { reject(err); }
        finally { area.remove(); }
      });
    }
    document.querySelectorAll('[data-copy]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        var target = document.querySelector(btn.getAttribute('data-copy'));
        if (!target) return;
        copyText(target.textContent.trim()).then(function () {
          showToast(t('copyOk'));
        }).catch(function () {
          showToast(t('copyFail'));
        });
      });
    });
    var reveals = document.querySelectorAll('.reveal');
    if ('IntersectionObserver' in window) {
      var io = new IntersectionObserver(function (entries) {
        entries.forEach(function (entry) {
          if (entry.isIntersecting) {
            entry.target.classList.add('in');
            io.unobserve(entry.target);
          }
        });
      }, { threshold: 0.08, rootMargin: '0px 0px -40px 0px' });
      reveals.forEach(function (el) { io.observe(el); });
    } else {
      reveals.forEach(function (el) { el.classList.add('in'); });
    }
})();
