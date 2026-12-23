(function () {
  try {
    var saved = localStorage.getItem('pdfcake_theme');
    var prefersDark =
      window.matchMedia &&
      window.matchMedia('(prefers-color-scheme: dark)').matches;
    var theme =
      saved === 'dark' || saved === 'light'
        ? saved
        : prefersDark
          ? 'dark'
          : 'light';
    if (theme === 'dark') {
      document.documentElement.classList.add('dark');
    } else {
      document.documentElement.classList.remove('dark');
    }
    var lang = localStorage.getItem('pdfcake_lang');
    if (lang === 'tr' || lang === 'en') {
      document.documentElement.lang = lang;
    }
  } catch (_err) {
    // Ignore storage access errors in restricted environments
  }
})();
