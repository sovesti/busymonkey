function selectorFor(element) {
  if (element.id) {
    const id = "#" + CSS.escape(element.id);
    if (document.querySelectorAll(id).length === 1) return id;
  }
  const parent = element.parentElement;
  if (!parent) return ":root";
  const index = Array.prototype.indexOf.call(parent.children, element) + 1;
  return `${selectorFor(parent)} > ${element.localName}:nth-child(${index})`;
}

document.addEventListener("click", (event) => {
  if (!event.isTrusted) return;
  const button = event.target.closest(
    'button, [role="button"], input:is([type="button"], [type="submit"], [type="reset"], [type="image"])'
  );
  if (button) chrome.runtime.sendMessage({ action: "click", selector: selectorFor(button) });
}, true);
