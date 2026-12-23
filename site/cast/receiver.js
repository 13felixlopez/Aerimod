"use strict";

const namespace = "urn:x-cast:local.aira.mod.presentation";
const context = cast.framework.CastReceiverContext.getInstance();
const cover = document.getElementById("cover");
const picture = document.getElementById("picture");
const title = document.getElementById("title");
const artist = document.getElementById("artist");
const lyrics = document.getElementById("lyrics");
const next = document.getElementById("next");
const defaultCover = "../icon-512.png";
let track = "";
let mode = "cover";

cover.addEventListener("error", () => {
  if (cover.getAttribute("src") !== defaultCover) cover.src = defaultCover;
});

context.addCustomMessageListener(namespace, ({ data }) => {
  if (!data || typeof data !== "object") return;
  if (data.type === "frame") {
    if (mode === "video" && data.track === track && typeof data.jpeg === "string") {
      picture.src = "data:image/jpeg;base64," + data.jpeg;
      picture.hidden = false;
    }
    return;
  }
  if (data.type !== "presentation") return;

  if (track !== data.track || mode !== data.mode) {
    picture.hidden = true;
    picture.removeAttribute("src");
  }
  track = data.track;
  mode = data.mode;
  document.body.classList.toggle("party", mode === "party");
  title.textContent = data.title || "Aira mod";
  artist.textContent = data.artist || "";
  const artwork = typeof data.cover === "string" && data.cover.startsWith("https://") ? data.cover : defaultCover;
  if (cover.getAttribute("src") !== artwork) cover.src = artwork;
  lyrics.hidden = (mode !== "lyrics" && mode !== "party") || !Array.isArray(data.lines) || data.lines.length === 0;
  next.hidden = mode !== "party" || !data.next;
  next.textContent = next.hidden ? "" : "A continuación: " + data.next;
  lyrics.replaceChildren();
  if (!lyrics.hidden) {
    data.lines.forEach((line, index) => {
      const entry = document.createElement("p");
      entry.textContent = line;
      entry.classList.toggle("active", data.active === index);
      lyrics.append(entry);
    });
  }
});

const options = new cast.framework.CastReceiverOptions();
options.customNamespaces = { [namespace]: cast.framework.system.MessageType.JSON };
context.start(options);
