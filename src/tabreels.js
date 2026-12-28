// Instagram kadang membuka profil biasa walau yang diminta tab Reels.
(() => {
  const m = /^\/([\w.]+)\/?$/.exec(location.pathname), t = m && document.querySelector(`a[href="/${m[1]}/reels/"]`);
  if (t) t.click();
})();
