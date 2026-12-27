"use strict";
// Only the generic home page restores the last explicit language selection.
try {
  const preference = localStorage.getItem("rust-for-python-developers:v1:language");
  if (preference === "fr") {
    location.replace("fr/index.html" + location.search + location.hash);
  }
} catch {
  // Storage can be disabled. The static page is already in English.
}
