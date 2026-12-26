// The little that has to happen inside the page. Everything else is in Rust: a click sends the
// command written in the element, and the answer replaces one region of the page.
"use strict";

const byId = (id) => document.getElementById(id);
const send = (command) => window.ipc.postMessage(JSON.stringify(command));

// Called by the app

function show(region, html) {
  const place = byId(region);
  if (!place) return;
  const selected = new Set(selectedIds());
  const frames = new Map([...place.querySelectorAll("iframe")].map((f) => [f.src, f]));
  const heights = new Map([...frames].map(([src, frame]) => [src, frame.style.height]));
  const open = new Set([...frames].filter(([, f]) => f.closest("details").open).map(([src]) => src));
  const line = region === "list" && document.activeElement.closest(".row")?.dataset.id;
  place.innerHTML = html;
  // An answer that arrives does not change what is being read.
  for (const frame of place.querySelectorAll("iframe")) {
    frame.style.height = heights.get(frame.src) ?? "";
    if (open.has(frame.src)) frame.closest("details").open = true;
  }
  if (region === "list") {
    for (const box of document.querySelectorAll(".row > input")) {
      box.checked = selected.has(Number(box.value));
    }
    updateSelection();
    if (line) place.querySelector(`.row[data-id="${line}"]`)?.focus();
  }
  if (region === "composer" && html) startWriting();
  if (region === "dialog") place.querySelector("input:not([type=checkbox]), button.main")?.focus();
  if (region === "context") {
    place.hidePopover();
    place.showPopover();
    place.style.left = `${Math.min(clickedAt.x, innerWidth - place.offsetWidth - 8)}px`;
    place.style.top = `${Math.max(8, Math.min(clickedAt.y, innerHeight - place.offsetHeight - 8))}px`;
    place.querySelector("button").focus();
  }
}

/** The style changed with the settings. The old one stays until the new one is here. */
function restyle(isSplit) {
  document.querySelector("main").toggleAttribute("data-split", isSplit);
  byId("list").hidden = !byId("reader").hidden && !isSplit;
  const old = document.querySelector("link[rel=stylesheet]");
  const link = old.cloneNode();
  link.href = `/style.css?${Date.now()}`;
  link.addEventListener("load", () => old.remove());
  old.after(link);
}

function showReader(open) {
  const wasHidden = byId("reader").hidden;
  byId("reader").hidden = !open;
  byId("list").hidden = open && !document.querySelector("main[data-split]");
  if (open && wasHidden) byId("reader").scrollTop = 0;
}

function goToTop() {
  byId("list").scrollTop = 0;
}

function showMaximized(on) {
  document.body.toggleAttribute("data-maximized", on);
}

let isRefreshing = false;
function showRefreshing(on) {
  isRefreshing = on;
  if (on) document.querySelector("header [data-command*=refresh]").ariaBusy = "true";
}

// The icon stops only after a whole turn, so that a quick refresh is seen too.
document.addEventListener("animationiteration", ({ target }) => {
  if (!isRefreshing) target.closest("[aria-busy]").ariaBusy = "false";
});

let toastTimer;
function toast(text) {
  byId("toast").textContent = text;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (byId("toast").textContent = ""), 6000);
}

// Clicks

byId("top-edge").addEventListener("mousedown", () => send({ do: "resize_from_top" }));

// On Windows, the browser itself moves the window, and none of this happens.
let isHoldingBar = false;
byId("title-bar").addEventListener("mousedown", ({ button, target }) => {
  isHoldingBar = !button && !target.closest("button");
});
byId("title-bar").addEventListener("mousemove", ({ buttons }) => {
  if (isHoldingBar && buttons) send({ do: "drag" });
  isHoldingBar = false;
});
byId("title-bar").addEventListener("dblclick", ({ target }) => {
  if (target.closest("button")) return;
  send({ do: "maximized" in document.body.dataset ? "restore" : "maximize" });
});

const OPEN_MENU = ".menu[open], #context:popover-open";

// What is open over the messages is put away by a click outside of it, and that click does nothing else.
document.addEventListener("click", (event) => {
  const { target } = event;
  const hasPlaces = "places" in document.body.dataset;
  const hasMenu = document.querySelector(OPEN_MENU) && !target.closest(".menu, #context");
  if (hasPlaces ? !target.closest("#sidebar") : hasMenu && target.closest("main")) {
    event.preventDefault();
    event.stopPropagation();
    closeMenus();
  }
  document.body.toggleAttribute("data-places", !hasPlaces && Boolean(target.closest("#places")));
}, true);

/** The back button of the phone. Says if there was something to put away. */
function goBack() {
  const menu = document.querySelector(".menu[open], :popover-open");
  if (menu) closeMenus(), menu.hidePopover?.();
  else if ("places" in document.body.dataset) document.body.removeAttribute("data-places");
  else if (byId("dialog").innerHTML) byId("dialog").innerHTML = "";
  else if (byId("composer").innerHTML) closeWriting();
  else if (!byId("reader").hidden) send({ do: "back" });
  else return false;
  return true;
}

let clickedAt = { x: 0, y: 0 };

document.addEventListener("click", (event) => {
  const target = event.target;
  // A click made with the keyboard has no place of its own.
  const { left: x, bottom: y } = target.getBoundingClientRect();
  clickedAt = event.detail ? { x: event.clientX, y: event.clientY } : { x, y };
  if (!target.closest(".menu")) closeMenus();
  if (target.id === "select-all") {
    for (const box of document.querySelectorAll(".row > input")) box.checked = target.checked;
  }
  if (target.matches("#select-all, .row > input")) return updateSelection();

  const element = target.closest("button, a, form, [data-command]");
  // Forms are sent below, not by a click on one of their fields.
  if (!element || element.type === "submit" || element.tagName === "FORM") return;
  if (element.dataset.format) return format(element.dataset.format);
  if (element.dataset.person) return addPerson(element.dataset.person);
  if ("close" in element.dataset) return closeWriting();
  if ("closeDialog" in element.dataset) return (byId("dialog").innerHTML = "");
  if ("images" in element.dataset) return showImages(element);
  if ("print" in element.dataset) return print(element.dataset.print);
  if ("removeFile" in element.dataset) return element.closest("li").remove(), (changed = true);
  if (element.dataset.command) run(element);
});

function run(element) {
  const command = JSON.parse(element.dataset.command);
  // Stars and menus are inside a line that opens or closes.
  event?.preventDefault();
  if ("selected" in element.dataset) {
    command.ids = selectedIds();
    if (!command.ids.length) return;
    byId("select-all").checked = false;
    for (const box of document.querySelectorAll(".row > input")) box.checked = false;
    updateSelection();
  }
  closeMenus();
  send(command);
}

function closeMenus() {
  for (const menu of document.querySelectorAll(".menu[open]")) menu.open = false;
  byId("context").hidePopover();
}

function selectedIds() {
  return [...document.querySelectorAll(".row > input:checked")].map((box) => Number(box.value));
}

function updateSelection() {
  byId("list").classList.toggle("selecting", selectedIds().length > 0);
}

// Forms: each field goes into the command, and "imap.host" goes into command.imap.host

document.addEventListener("submit", (event) => {
  event.preventDefault();
  const form = event.target;
  if (form.dataset.draft) return sendDraft("send");
  const command = JSON.parse(form.dataset.command);
  const isUsed = (f) => f.name && f.type !== "submit" && (f.type !== "radio" || f.checked);
  const fields = [...form.elements].filter(isUsed);
  if (event.submitter?.name) fields.push(event.submitter);
  for (const field of fields) {
    const path = field.name.split(".");
    const last = path.pop();
    const place = path.reduce((object, key) => object[key], command);
    place[last] = field.type === "checkbox" ? field.checked : field.value;
  }
  closeMenus();
  send(command);
});

// The settings are saved as they change.
document.addEventListener("change", ({ target }) => {
  if (target.form && "auto" in target.form.dataset) target.form.requestSubmit();
});

// Messages: each frame grows to the height of its text, and its links open in the browser

document.addEventListener("load", ({ target }) => {
  if (target.tagName !== "IFRAME" || !target.contentDocument?.body) return;
  const inside = target.contentDocument;
  const fit = () => {
    const { scrollTop } = byId("reader");
    target.style.height = 0; // a page is never shorter than its frame
    target.style.height = `${inside.documentElement.scrollHeight}px`;
    byId("reader").scrollTop = scrollTop;
  };
  new ResizeObserver(fit).observe(inside.body);
  fit();
  inside.addEventListener("click", (event) => {
    const link = event.target.closest?.("a[href], area[href]");
    if (!link) return;
    event.preventDefault();
    send({ do: "open_link", url: link.getAttribute("href").trim() });
  });
  inside.addEventListener("contextmenu", keepOnlyUsefulMenus);
  inside.addEventListener("keydown", onKey);
}, true);

function showImages(button) {
  const frame = button.closest(".message").querySelector("iframe");
  frame.src = `${frame.src}?images`;
  button.closest(".notice").remove();
}

function print(id) {
  closeMenus();
  const frames = [...document.querySelectorAll("#reader iframe")];
  frames.find((f) => new URL(f.src).pathname === `/message/${id}`)?.contentWindow.print();
}

// The menu of the browser is for text only: it could also reload the page.
function keepOnlyUsefulMenus(event) {
  const button = event.target.closest?.("[title]:not([type=submit], iframe)");
  if (event.pointerType === "touch" && button?.title) {
    event.preventDefault();
    return showTip(button);
  }
  const row = event.target.closest?.(".row");
  if (row) {
    event.preventDefault();
    clickedAt = { x: event.clientX, y: event.clientY };
    return send({ do: "menu", id: Number(row.dataset.id), is_in_reader: false });
  }
  const isText = event.target.closest?.("input, textarea, [contenteditable]");
  if (!isText && !event.view.getSelection().toString()) event.preventDefault();
}
document.addEventListener("contextmenu", keepOnlyUsefulMenus);

/** A finger has no hover, so holding it on a button tells what the button does. */
function showTip(button) {
  const tip = byId("tip");
  tip.textContent = button.title;
  tip.showPopover();
  const { left, top, bottom, width } = button.getBoundingClientRect();
  const { offsetWidth, offsetHeight } = tip;
  const x = left + (width - offsetWidth) / 2;
  tip.style.left = `${Math.max(8, Math.min(x, innerWidth - offsetWidth - 8))}px`;
  tip.style.top = `${top > offsetHeight + 8 ? top - offsetHeight - 6 : bottom + 6}px`;
  clearTimeout(tip.timer);
  tip.timer = setTimeout(() => tip.hidePopover(), 2500);
}
document.addEventListener("pointerdown", () => byId("tip").hidePopover());

// Writing

let changed = false;

function startWriting() {
  changed = false;
  const form = byId("composer").querySelector("form");
  addFiles(JSON.parse(form.dataset.draft).files);
  changed = false;
  const first = [form.elements.to, form.elements.subject].find((field) => !field.value);
  if (first) first.focus();
  else byId("editor").focus();
}

function addFiles(files) {
  for (const file of files) {
    const line = document.createElement("li");
    line.dataset.file = JSON.stringify(file);
    const name = document.createElement("span");
    name.textContent = file.name;
    const remove = document.createElement("button");
    remove.type = "button";
    remove.dataset.removeFile = "";
    remove.textContent = "×";
    line.append(name, remove);
    byId("files").append(line);
    changed = true;
  }
}

function sendDraft(what) {
  const form = byId("composer").querySelector("form");
  if (!form || form.inert) return;
  const draft = JSON.parse(form.dataset.draft);
  for (const name of ["to", "cc", "bcc", "subject"]) draft[name] = form.elements[name].value;
  draft.account = Number(form.elements.account.value);
  draft.html = byId("editor").innerHTML;
  draft.files = [...byId("files").children].map((line) => JSON.parse(line.dataset.file));
  form.inert = true;
  send({ do: what, draft });
}

/** Lets the person go on writing after something failed. */
function unlock() {
  const form = byId("composer").querySelector("form");
  if (form) form.inert = false;
}

function closeWriting() {
  if (changed) sendDraft("save_draft");
  else send({ do: "close_writing" });
}

function format(command) {
  byId("editor").focus();
  document.execCommand(command);
}

const isAddress = (field) => ["to", "cc", "bcc"].includes(field.name);
let addressField;

document.addEventListener("input", ({ target }) => {
  if (!target.closest("#composer")) return;
  changed = true;
  if (!isAddress(target)) return;
  addressField = target;
  const text = target.value.split(/[,;]/).pop().trim();
  target.closest("label").after(byId("suggestions"));
  if (text.length > 1) send({ do: "suggest", text });
  else byId("suggestions").innerHTML = "";
});

document.addEventListener("focusin", ({ target }) => {
  if (target.closest("#composer") && target !== addressField && !target.closest("#suggestions")) {
    byId("suggestions").innerHTML = "";
  }
});

function addPerson(person) {
  const before = addressField.value.split(/[,;]/).slice(0, -1).map((part) => `${part.trim()}, `);
  addressField.value = `${before.join("")}${person}, `;
  byId("suggestions").innerHTML = "";
  addressField.focus();
}

document.addEventListener("paste", (event) => {
  // An image pasted in the text would not arrive. Files are attached with the button.
  const { types } = event.clipboardData;
  if (types.includes("Files") && !types.includes("text/html")) event.preventDefault();
});

// Keyboard, with the same keys as Gmail

const inList = {
  j: () => moveFocus(1),
  k: () => moveFocus(-1),
  ArrowDown: () => moveFocus(1),
  ArrowUp: () => moveFocus(-1),
  x: () => document.activeElement.querySelector?.(":scope > input")?.click(),
};
const inReader = {
  u: () => send({ do: "back" }),
  Escape: () => send({ do: "back" }),
  r: () => document.querySelector(".answers button:nth-child(1)").click(),
  a: () => document.querySelector(".answers button:nth-child(2)").click(),
  f: () => document.querySelector(".answers button:nth-child(3)").click(),
};
const anywhere = {
  c: () => send({ do: "write" }),
  "/": () => byId("search").select(),
  e: () => act("archive"),
  "#": () => act("delete"),
  Delete: () => act("delete"),
};

document.addEventListener("keydown", onKey);

function onKey(event) {
  const { key, ctrlKey, altKey, metaKey, target } = event;
  if (ctrlKey && key === "Enter" && target.closest("#composer")) return sendDraft("send");
  if (key === "Escape") {
    if (document.querySelector("#help:popover-open")) return; // the browser closes it
    if (document.querySelector(OPEN_MENU)) return closeMenus();
    if (byId("dialog").innerHTML) document.activeElement.blur(); // saves what was being changed
    if (byId("dialog").innerHTML) return (byId("dialog").innerHTML = "");
    if (byId("suggestions")?.innerHTML) return (byId("suggestions").innerHTML = "");
  }
  if (ctrlKey || altKey || metaKey) return;
  if (target.closest("input:not([type=checkbox]), textarea, select, [contenteditable]")) return;
  if (byId("dialog").innerHTML) return;
  if (key === "Enter" && target.matches(".row")) return run(target);
  const isReading = !byId("reader").hidden;
  const isInList = !isReading || target.closest?.("#list");
  const keys = { ...(isReading && inReader), ...(isInList && inList) };
  const action = keys[key] ?? anywhere[key];
  if (!action) return;
  event.preventDefault();
  action();
}

function moveFocus(step) {
  const rows = [...document.querySelectorAll(".row")];
  const at = rows.indexOf(document.activeElement.closest(".row"));
  rows[Math.max(0, Math.min(rows.length - 1, at + step))]?.focus();
}

/** On the open conversation, the selected ones, or the one in focus. */
function act(what) {
  const focused = document.activeElement.closest(".row");
  if (!byId("reader").hidden && !focused) {
    const buttons = [...document.querySelectorAll("#reader .actions button")];
    return buttons.find((b) => JSON.parse(b.dataset.command).do === what)?.click();
  }
  const ids = selectedIds();
  if (!ids.length && focused) ids.push(Number(focused.dataset.id));
  if (ids.length) send({ do: what, ids });
}

send({ do: "ready" });
