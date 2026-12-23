let timer = null;

function stop() {
  clearInterval(timer);
  timer = null;
  chrome.action.setBadgeText({ text: "" });
}

stop();

chrome.action.onClicked.addListener((tab) => {
  if (timer !== null) {
    stop();
    return;
  }

  const windowId = tab.windowId;
  timer = setInterval(async () => {
    try {
      const tabs = await chrome.tabs.query({ windowId });
      if (timer === null) return;
      if (tabs.length === 0) {
        stop();
        return;
      }

      tabs.sort((a, b) => a.index - b.index);
      const current = tabs.findIndex((tab) => tab.active);
      const next = tabs[(current + 1) % tabs.length];
      await chrome.tabs.update(next.id, { active: true });
    } catch {
      stop();
    }
  }, 5000);

  chrome.action.setBadgeText({ text: "ON" });
});

let socket = null;
let retry = null;

chrome.runtime.onMessage.addListener((message, _sender, reply) => {
  const connected = socket?.readyState === WebSocket.OPEN;
  if (connected) socket.send(JSON.stringify(message));
  reply(connected);
});

async function getCoordinates(selector) {
  try {
    const [tab] = await chrome.tabs.query({
      active: true,
      lastFocusedWindow: true,
    });
    const zoom = await chrome.tabs.getZoom(tab.id);
    return await chrome.tabs.sendMessage(tab.id, { selector, zoom });
  } catch {
    return { error: "tab_unavailable" };
  }
}

function connect() {
  if (socket) return;
  clearTimeout(retry);

  const connection = new WebSocket("ws://127.0.0.1:17845/ws");
  socket = connection;

  connection.onmessage = async ({ data }) => {
    if (!data) return;
    const { selector, id } = JSON.parse(data) ?? {};
    if (typeof selector !== "string") return;
    const result = await getCoordinates(selector);
    if (connection.readyState === WebSocket.OPEN) {
      connection.send(
        JSON.stringify({ action: "coordinates", id, selector, ...result }),
      );
    }
  };
  connection.onerror = () => connection.close();
  connection.onclose = () => {
    socket = null;
    retry = setTimeout(connect, 3000);
  };
}

chrome.alarms.create("reconnect", { periodInMinutes: 1 });
chrome.alarms.onAlarm.addListener((alarm) => {
  if (alarm.name === "reconnect") connect();
});
chrome.runtime.onStartup.addListener(connect);

connect();
