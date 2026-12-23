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

document.addEventListener(
  "click",
  (event) => {
    if (!event.isTrusted || !event.detail) return;
    var button = event.target.closest(
      'button, [role="button"], input:is([type="button"], [type="submit"], [type="reset"], [type="image"])',
    );
    if (!button && event.target.tagName === 'A') {
      button = event.target;
    }
    if (button)
      chrome.runtime.sendMessage({
        action: "click",
        selector: selectorFor(button),
        timestamp: Math.round(performance.timeOrigin + event.timeStamp),
        position: [Math.round(event.screenX), Math.round(event.screenY)],
      });
  },
  true,
);

let pointer;
function rememberPointer(event) {
  if (!event.isTrusted) return;
  pointer = {
    x: event.screenX - window.screenX,
    y: event.screenY - window.screenY,
    clientX: event.clientX,
    clientY: event.clientY,
  };
}
document.addEventListener("pointermove", rememberPointer, true);
document.addEventListener("pointerdown", rememberPointer, true);
window.addEventListener("resize", () => {
  pointer = null;
});

function coordinates(selector, zoom) {
  const matches = document.querySelectorAll(selector);
  if (!matches.length) return { error: "not_found" };
  if (matches.length > 1) return { error: "ambiguous_selector" };
  const element = matches[0];
  const rect = element.getBoundingClientRect();
  const x = rect.left + rect.width / 2;
  const y = rect.top + rect.height / 2;
  if (
    !rect.width ||
    !rect.height ||
    !element.contains(document.elementFromPoint(x, y))
  ) {
    return { error: "not_visible" };
  }
  if (!pointer) return { error: "pointer_required" };
  return {
    x: Math.round(window.screenX + pointer.x + (x - pointer.clientX) * zoom),
    y: Math.round(window.screenY + pointer.y + (y - pointer.clientY) * zoom),
  };
}

chrome.runtime.onMessage.addListener(({ selector, zoom }, _sender, reply) => {
  try {
    reply(coordinates(selector, zoom));
  } catch {
    reply({ error: "invalid_selector" });
  }
});
