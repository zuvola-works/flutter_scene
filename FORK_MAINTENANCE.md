# Fork maintenance

This fork tracks tagged upstream releases. Keep the upstream branch clean.
Create a maintenance branch from the exact upstream package tag and use a
working branch and pull request for the fork-specific changes. For a new
upstream release, port only changes still required, preserving separate
commits for independent concerns. Do not merge unrelated upstream HEADs
into the maintenance branch or force-push published branches.

## Upgrade checklist

1. Read the upstream changelogs and patch registry below. Check whether
   the KCC fix is already upstream. Compare the exact Rapier/Parry
   dependency revisions and build the native shim for native and wasm32
   before committing to a version upgrade.
2. Pin Rapier to the accepted immutable git revision (or use upstream
   when the patch is no longer necessary); regenerate Cargo.lock only
   when dependencies change. Use the same lock and Rust toolchain for
   local QA and CI. Review the dependency diff.
3. Run the KCC regressions, existing native and browser physics tests,
   snapshot round-trip/rejection tests, and check source compatibility.
   Verify the actual native and Wasm artifacts, including on supported
   target platforms. Recheck upstream test contracts rather than
   loosening assertions to conceal regressions.
4. Validate the build matrix using the PR workflow. Publish only from a
   unique tag on the reviewed source revision, e.g.
   `flutter_scene_rapier-fork-0.5.2-rapier0.36.1-r1`. The tag identifies
   the **binary source**; create another tag for changed binaries. Never
   overwrite release assets under an existing tag.
5. Copy `native_binaries.json` and `wasm_release.dart` from the matching
   release into `packages/flutter_scene_rapier/` and
   `packages/flutter_scene_rapier/lib/src/ffi/`, respectively, in the
   consumer-package PR. Verify the release's `build_info.json` source SHA
   and Cargo.lock digest, and verify downloaded assets against the manifest.
   The configuration-only commit must not change the Rust sources or lock.
6. For Web, serve the release's exact wasm file at the relative path
   `rapier/<tag>/flutter_scene_rapier_native.wasm` on the app origin, or use
   a CORS-enabled mirror via
   `--dart-define=FLUTTER_SCENE_RAPIER_WASM_BASE_URL=<base>`.
   Both paths use the generated checksum. The full URL override is for
   development only. If using the Worker in `tool/wasm_cors_proxy`,
   deploy it under your own account; the upstream Worker is not a fork mirror.
7. Pin consumers to the reviewed package commit and test actual downloaded
   binaries and application behavior. Record results in the PR. Keep prior
   version branches/tags for reproducibility.

## Patch registry

| Concern | Baseline / rationale | Regression and retirement |
| --- | --- | --- |
| KCC horizontal motion | Rapier 0.36.1, [upstream issue #1019](https://github.com/dimforge/rapier/issues/1019), [fork PR #2](https://github.com/zuvola-works/rapier/pull/2) | Nine KCC regressions, remove when upstream fix passes |
| Rapier shim compatibility | flutter_scene_rapier 0.5.2 / [PR #1](https://github.com/zuvola-works/flutter_scene/pull/1), soft body set and contact accessors | Native/Wasm build and physics tests; retire when upstream supports the chosen Rapier |
| Snapshot namespace | ZRPS v1 for the Rapier 0.36 serialization; upstream FSRS is distinct | Reject incompatible formats, preserve live state on rejection; bump fork version only for incompatible payload changes; no migration when returning to upstream |
| Distribution | Exact source and lock, fork-specific release tags and generated metadata | Cross-build matrix, checksums and actual consumer loading; remove when using upstream binaries again |

## Known limitations

The upstream macOS source hook can fail to load Rust proc macros with
certain Xcode/Rust/deployment-target combinations. Do not silently remove
the requested deployment target. Prefer the matching verified prebuilt;
source fallback needs separate validation on affected toolchains.
Intel macOS, Intel iOS simulator and i686 Android currently use source
fallback. Windows arm64 prebuilt is optional. Cross-build success does
not replace runtime testing on devices.
