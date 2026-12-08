// Offline support for the statically hosted build.
//
// - Page navigations: network first (so a new deploy is picked up),
//   falling back to the cached page when offline.
// - Everything else from this origin: cache first. dx hashes asset file
//   names, so a cached asset never goes stale.
const CACHE = "sudoku-v1";
const PRECACHE = ["./", "./manifest.webmanifest", "./icon-192.png"];

self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE).then((c) => c.addAll(PRECACHE)));
  self.skipWaiting();
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((k) => k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

// The page fetches its hashed wasm/js/css before this worker controls it,
// so it sends us those URLs once we are ready (see index.html).
self.addEventListener("message", (event) => {
  const urls = event.data && event.data.type === "precache" ? event.data.urls : null;
  if (!Array.isArray(urls)) return;
  const sameOrigin = urls.filter((u) => {
    try {
      return new URL(u).origin === self.location.origin;
    } catch {
      return false;
    }
  });
  // Cache this build's assets, then drop assets from older builds (dx puts
  // a content hash in asset file names, so old entries are never reused).
  const keep = new Set([...PRECACHE, ...sameOrigin].map((u) => new URL(u, self.location).href));
  event.waitUntil(
    caches.open(CACHE).then(async (c) => {
      await c.addAll(sameOrigin);
      for (const req of await c.keys()) {
        if (!keep.has(req.url)) await c.delete(req);
      }
    }),
  );
});

self.addEventListener("fetch", (event) => {
  const req = event.request;
  const url = new URL(req.url);
  if (req.method !== "GET" || url.origin !== self.location.origin) return;

  if (req.mode === "navigate") {
    event.respondWith(
      fetch(req)
        .then((res) => {
          // Never replace the cached page with an error page from the host.
          if (res.ok) {
            const copy = res.clone();
            caches.open(CACHE).then((c) => c.put("./", copy));
          }
          return res;
        })
        .catch(() => caches.match("./")),
    );
    return;
  }

  event.respondWith(
    caches.match(req).then(
      (hit) =>
        hit ||
        fetch(req).then((res) => {
          if (res.ok) {
            const copy = res.clone();
            caches.open(CACHE).then((c) => c.put(req, copy));
          }
          return res;
        }),
    ),
  );
});
