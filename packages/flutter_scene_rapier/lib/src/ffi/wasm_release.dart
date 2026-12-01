// The release workflow emits a copy of this file with the matching tag
// and SHA-256. Keep it together with native_binaries.json.
//
// By default, host the release module at the relative, same-origin path
// rapier/<tag>/flutter_scene_rapier_native.wasm. A CORS-enabled mirror can
// be selected using FLUTTER_SCENE_RAPIER_WASM_BASE_URL without bypassing
// checksum verification. FLUTTER_SCENE_RAPIER_WASM_URL remains a local
// development override (no checksum verification).

const String wasmReleaseBaseUrl = String.fromEnvironment(
  'FLUTTER_SCENE_RAPIER_WASM_BASE_URL',
  defaultValue: 'rapier',
);

const String wasmReleaseTag = '';
const String wasmFileName = 'flutter_scene_rapier_native.wasm';
const String wasmSha256 = '';
