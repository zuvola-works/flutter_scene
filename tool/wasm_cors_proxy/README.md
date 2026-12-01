# wasm CORS proxy

A Cloudflare Worker that re-serves the `flutter_scene_rapier` WebAssembly
module (a GitHub release asset) with CORS headers, so the web backend can
fetch it cross-origin. GitHub release assets have no
`Access-Control-Allow-Origin` header, which a browser `fetch` requires.

The module stays a release asset (the same one the native build hook
downloads); this proxy only adds CORS and caching. The web backend
verifies the module's sha256 after download, so the proxy is untrusted
transport.

## Deploy

```sh
npx wrangler login      # one time, against the Cloudflare account
npx wrangler deploy     # from this directory
```

`deploy` prints the worker URL, e.g.
`https://flutter-scene-wasm.<subdomain>.workers.dev`. Build the web app with
`--dart-define=FLUTTER_SCENE_RAPIER_WASM_BASE_URL=<worker-url>`.
Use the generated release tag and SHA-256 from the matching release.
Alternatively host the module under the same-origin relative path
`rapier/<tag>/flutter_scene_rapier_native.wasm` without a Worker.

The web backend then fetches
`<worker-url>/<tag>/flutter_scene_rapier_native.wasm`, which the worker
maps to the matching GitHub release asset.

## Verify CORS

```sh
curl -sIL -H 'Origin: https://example.com' \
  https://flutter-scene-wasm.<subdomain>.workers.dev/<tag>/flutter_scene_rapier_native.wasm \
  | grep -i access-control-allow-origin
```
