/*
 * Keeps one release of the site for use without a network. Everything of a release is stored at
 * once and served from there, so files of two releases never meet. A new release waits until all
 * pages of the old one are closed.
 */
const VERSION = '__VERSION__';
const FILES = __FILES__;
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
