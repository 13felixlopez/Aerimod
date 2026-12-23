const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { test } = require("node:test");
const vm = require("node:vm");

test("the receiver switches between cover, video, lyrics, and party", () => {
  const elements = new Map();
  let listener;
  const namespace = "urn:x-cast:local.aira.mod.presentation";
  const newElement = () => ({
    hidden: true,
    children: [],
    classList: { toggle(name, active) { this[name] = active; } },
    getAttribute(name) { return this[name]; },
    removeAttribute(name) { delete this[name]; },
    addEventListener() {},
    replaceChildren() { this.children = []; },
    append(child) { this.children.push(child); },
  });
  const context = {
    addCustomMessageListener(name, fn) {
      assert.equal(name, namespace);
      listener = fn;
    },
    start(options) {
      assert.equal(options.customNamespaces[namespace], "JSON");
    },
  };
  const document = {
    body: { classList: { toggle() {} } },
    getElementById(id) {
      if (!elements.has(id)) elements.set(id, newElement());
      return elements.get(id);
    },
    createElement: newElement,
  };
  const cast = {
    framework: {
      CastReceiverContext: { getInstance: () => context },
      CastReceiverOptions: class {},
      system: { MessageType: { JSON: "JSON" } },
    },
  };
  const receiver = path.join(__dirname, "../../site/cast/receiver.js");
  vm.runInNewContext(fs.readFileSync(receiver, "utf8"), { cast, document });

  const send = (data) => listener({ data });
  const cover = elements.get("cover");
  const picture = elements.get("picture");
  const lyrics = elements.get("lyrics");
  send({ type: "presentation", mode: "cover", track: "a", cover: "https://example.com/cover.png" });
  assert.equal(cover.src, "https://example.com/cover.png");

  send({ type: "presentation", mode: "video", track: "a" });
  send({ type: "frame", track: "b", jpeg: "YWJj" });
  assert.equal(picture.hidden, true);
  send({ type: "frame", track: "a", jpeg: "YWJj" });
  assert.equal(picture.hidden, false);

  send({ type: "presentation", mode: "lyrics", track: "a", lines: ["One", "<Two>"], active: 1 });
  assert.equal(picture.hidden, true);
  assert.equal(lyrics.hidden, false);
  assert.equal(lyrics.children[1].textContent, "<Two>");
  assert.equal(lyrics.children[1].classList.active, true);

  send({ type: "presentation", mode: "party", track: "a", lines: ["Sing"], active: 0, next: "Next song" });
  assert.equal(lyrics.hidden, false);
  assert.equal(elements.get("next").hidden, false);
  assert.equal(elements.get("next").textContent, "A continuación: Next song");

  send({ type: "presentation", mode: "lyrics", track: "b", lines: [] });
  assert.equal(lyrics.hidden, true);
  assert.equal(cover.src, "../icon-512.png");
});
