  (function () {
    var root = document.documentElement;
    var LANG_KEY = 'tessera-lang';
    var THEME_KEY = 'tessera-theme';
    var langToggle = document.getElementById('lang-toggle');
    var themeToggle = document.getElementById('theme-toggle');

    var UI = {
      zh: {
        themeToLight: '切换到浅色模式',
        themeToDark: '切换到深色模式',
        langToEn: '切换到英文',
        langToZh: '切换到中文'
      },
      en: {
        themeToLight: 'Switch to light mode',
        themeToDark: 'Switch to dark mode',
        langToEn: 'Switch to English',
        langToZh: 'Switch to Chinese'
      }
    };

    function t(key) {
      var pack = UI[root.dataset.lang === 'en' ? 'en' : 'zh'];
      return pack[key] || UI.zh[key] || key;
    }

    function syncThemeToggle() {
      var dark = root.dataset.theme !== 'light';
      var label = dark ? t('themeToLight') : t('themeToDark');
      themeToggle.setAttribute('aria-checked', dark ? 'true' : 'false');
      themeToggle.setAttribute('aria-label', label);
      themeToggle.title = label;
    }

    var META = {
      zh: {
        title: 'tessera-cli 用法：命令行扫描磁盘并导出报告 — Tessera',
        description: 'tessera-cli 命令参考：scan 子命令、--json/--csv/--html/--snapshot 导出、--min-size、--depth、--threads、--streams、--csv-limit 参数、退出码与 SSH 定时任务示例。',
        ogTitle: 'tessera-cli 用法：命令行扫描磁盘并导出报告 — Tessera',
        ogDescription: '无窗口扫描、导出 JSON/CSV/HTML 与快照，适合 SSH、定时任务和流水线。含全部参数、退出码与示例。'
      },
      en: {
        title: 'tessera-cli reference: scan disks and export reports — Tessera',
        description: 'Command line reference for tessera-cli: the scan subcommand, --json/--csv/--html/--snapshot exports, --min-size, --depth, --threads, --streams, --csv-limit, exit codes and cron examples.',
        ogTitle: 'tessera-cli reference: scan disks and export reports — Tessera',
        ogDescription: 'Headless scans that write JSON, CSV, HTML or snapshots for SSH, scheduled jobs and pipelines.'
      }
    };

    function stored(key) {
      try { return localStorage.getItem(key); } catch (err) { return null; }
    }

    function metaEl(selector) { return document.querySelector(selector); }

    function applyMeta(lang) {
      var pack = META[lang] || META.zh;
      document.title = pack.title;
      var desc = metaEl('meta[name="description"]');
      if (desc) desc.setAttribute('content', pack.description);
      var ogTitle = metaEl('meta[property="og:title"]');
      if (ogTitle) ogTitle.setAttribute('content', pack.ogTitle);
      var ogDesc = metaEl('meta[property="og:description"]');
      if (ogDesc) ogDesc.setAttribute('content', pack.ogDescription);
      var twTitle = metaEl('meta[name="twitter:title"]');
      if (twTitle) twTitle.setAttribute('content', pack.ogTitle);
      var twDesc = metaEl('meta[name="twitter:description"]');
      if (twDesc) twDesc.setAttribute('content', pack.ogDescription);
    }

    function setLang(lang, persist) {
      lang = lang === 'en' ? 'en' : 'zh';
      root.lang = lang === 'en' ? 'en' : 'zh-CN';
      root.dataset.lang = lang;
      applyMeta(lang);
      langToggle.textContent = lang === 'en' ? '中文' : 'EN';
      langToggle.setAttribute('aria-label', lang === 'en' ? t('langToZh') : t('langToEn'));
      langToggle.title = langToggle.getAttribute('aria-label');
      syncThemeToggle();
      if (persist) {
        try { localStorage.setItem(LANG_KEY, lang); } catch (err) { /* private mode */ }
        try {
          var url = new URL(window.location.href);
          if (lang === 'en') url.searchParams.set('lang', 'en');
          else url.searchParams.delete('lang');
          history.replaceState(null, '', url.pathname + url.search + url.hash);
        } catch (err) { /* file:// */ }
      }
    }

    function setTheme(theme, persist) {
      root.dataset.theme = theme === 'light' ? 'light' : 'dark';
      document.querySelector('meta[name="theme-color"]').setAttribute('content', theme === 'light' ? '#f5f7f1' : '#080b0a');
      syncThemeToggle();
      if (persist) {
        try { localStorage.setItem(THEME_KEY, theme); } catch (err) { /* private mode */ }
      }
    }

    var params = new URLSearchParams(window.location.search);
    var langParam = params.get('lang');
    var lang = langParam === 'en' || langParam === 'zh' ? langParam : (stored(LANG_KEY) || ((navigator.language || 'zh').toLowerCase().indexOf('zh') === 0 ? 'zh' : 'en'));
    setLang(lang, false);

    var theme = stored(THEME_KEY) || (window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark');
    setTheme(theme, false);

    langToggle.addEventListener('click', function () {
      setLang(root.dataset.lang === 'en' ? 'zh' : 'en', true);
    });
    themeToggle.addEventListener('click', function () {
      setTheme(root.dataset.theme === 'light' ? 'dark' : 'light', true);
    });
  })();
