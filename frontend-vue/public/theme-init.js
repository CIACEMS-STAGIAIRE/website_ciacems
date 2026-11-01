(function () {
  var key = 'ciacems-theme'
  var pref = localStorage.getItem(key)
  if (pref === 'light' || pref === 'dark') document.documentElement.dataset.theme = pref
})()
