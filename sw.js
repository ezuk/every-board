/*
 * Keeps one release of the site for use without a network. Everything of a release is stored at
 * once and served from there, so files of two releases never meet. A new release waits until all
 * pages of the old one are closed.
 */
const VERSION = '6a242ced37a7';
const FILES = ["./","./app.webmanifest","./assets/figtree-latin-ext-wght-normal-Bvw4GXKz.woff2","./assets/figtree-latin-wght-normal-BotCrtXF.woff2","./assets/gloock-latin-400-normal-Cj4tmOuw.woff2","./assets/gloock-latin-ext-400-normal-CXtYr7if.woff2","./assets/index-C2qd_Pbr.css","./assets/index-PpUCR86z.js","./assets/instrument-sans-latin-ext-wght-normal-8NMZjYNS.woff2","./assets/instrument-sans-latin-wght-normal-C3if3YWj.woff2","./assets/ludii_bg-gRBki19G.wasm","./assets/worker-DAKF0DvF.js","./data-8ba88e1e90c5/library.json","./data-8ba88e1e90c5/pack.json","./data-8ba88e1e90c5/pictures/0.json","./data-8ba88e1e90c5/pictures/1.json","./data-8ba88e1e90c5/pictures/10.json","./data-8ba88e1e90c5/pictures/11.json","./data-8ba88e1e90c5/pictures/12.json","./data-8ba88e1e90c5/pictures/13.json","./data-8ba88e1e90c5/pictures/14.json","./data-8ba88e1e90c5/pictures/15.json","./data-8ba88e1e90c5/pictures/16.json","./data-8ba88e1e90c5/pictures/17.json","./data-8ba88e1e90c5/pictures/18.json","./data-8ba88e1e90c5/pictures/19.json","./data-8ba88e1e90c5/pictures/2.json","./data-8ba88e1e90c5/pictures/20.json","./data-8ba88e1e90c5/pictures/21.json","./data-8ba88e1e90c5/pictures/22.json","./data-8ba88e1e90c5/pictures/23.json","./data-8ba88e1e90c5/pictures/24.json","./data-8ba88e1e90c5/pictures/25.json","./data-8ba88e1e90c5/pictures/26.json","./data-8ba88e1e90c5/pictures/3.json","./data-8ba88e1e90c5/pictures/4.json","./data-8ba88e1e90c5/pictures/5.json","./data-8ba88e1e90c5/pictures/6.json","./data-8ba88e1e90c5/pictures/7.json","./data-8ba88e1e90c5/pictures/8.json","./data-8ba88e1e90c5/pictures/9.json","./icon.svg","./third-party.txt"];
const CACHE = `every-board ${self.registration.scope} ${VERSION}`;

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches
      .open(CACHE)
      .then((cache) => cache.addAll(FILES.map((file) => new Request(file, { cache: 'no-cache' })))),
  );
});

self.addEventListener('activate', (event) => {
  const old = (name) =>
    name.startsWith(`every-board ${self.registration.scope} `) && name !== CACHE;
  event.waitUntil(
    caches
      .keys()
      .then((names) => Promise.all(names.filter(old).map((name) => caches.delete(name))))
      .then(() => self.clients.claim()),
  );
});

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET') return;
  event.respondWith(
    caches.open(CACHE).then(async (cache) => {
      // A file of the release is itself. Any other address that is opened is the page.
      const file =
        (await cache.match(request, { ignoreVary: true })) ??
        (request.mode === 'navigate' ? await cache.match('./', { ignoreVary: true }) : undefined);
      return file ?? fetch(request);
    }),
  );
});
