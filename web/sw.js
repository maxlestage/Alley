// Le service worker d'Alley : ses pages publiques et ses fichiers s'ouvrent sans réseau.
// (Le seul script écrit à la main : les navigateurs n'acceptent un service worker que
// sous cette forme. `src/assets.rs` remplit les noms entre deux « __ ».)
//
// Il ne garde que ce qui est dans PAGES et FILES. Jamais l'API, ni l'application, ni un
// salon, ni un message : ces requêtes passent sans qu'il y touche.
//
// Plusieurs sites partagent l'origine de GitHub Pages, donc aussi les caches : tout cache
// d'Alley commence par PREFIX, et seuls ceux-là sont effacés.
const PREFIX = "alley-";
const CACHE = PREFIX + "__VERSION__"; // l'empreinte de tout le site : nouvelle à chaque mise à jour
const BASE = __BASE__;
const PAGES = __PAGES__;
const FILES = __FILES__;
const PRECACHE = __PRECACHE__;
const OFFLINE = __OFFLINE__; // la page « Pas de réseau », dans chaque langue

self.addEventListener("install", (event) => {
  // « reload » : une ancienne copie du navigateur ne doit pas entrer dans le nouveau cache.
  event.waitUntil(
    caches.open(CACHE)
      .then((cache) => cache.addAll(PRECACHE.map((url) => new Request(url, { cache: "reload" }))))
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys()
      .then((names) => Promise.all(
        names.filter((name) => name.startsWith(PREFIX) && name !== CACHE).map((name) => caches.delete(name)),
      ))
      .then(() => self.clients.claim()),
  );
});

async function save(key, response) {
  if (response.ok && response.type === "basic") {
    await (await caches.open(CACHE)).put(key, response);
  }
}

// Une page : le réseau d'abord, toujours à jour. Sans réseau, la copie d'une page
// publique, sinon la page « Pas de réseau » dans la langue de l'adresse.
async function page(event, path) {
  try {
    const response = await fetch(event.request);
    if (PAGES.includes(path)) event.waitUntil(save(path, response.clone()));
    return response;
  } catch {
    const cache = await caches.open(CACHE);
    const lang = path.slice(BASE.length).split("/")[0];
    return (PAGES.includes(path) && (await cache.match(path)))
      || (await cache.match(OFFLINE[lang] || OFFLINE.fr))
      || Response.error();
  }
}

// Un fichier : la copie tout de suite, rafraîchie derrière.
async function file(event) {
  const cached = await (await caches.open(CACHE)).match(event.request);
  const network = fetch(event.request).then((response) => {
    event.waitUntil(save(event.request, response.clone()));
    return response;
  });
  if (!cached) return network;
  event.waitUntil(network.catch(() => {}));
  return cached;
}

self.addEventListener("fetch", (event) => {
  const { request } = event;
  const url = new URL(request.url);
  if (request.method !== "GET" || url.origin !== self.location.origin) return;
  if (!url.pathname.startsWith(BASE)) return;
  if (request.mode === "navigate") event.respondWith(page(event, url.pathname));
  else if (FILES.includes(url.pathname)) event.respondWith(file(event));
});
