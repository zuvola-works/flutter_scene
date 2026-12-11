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
   dependency revisions and build the native shim for the maintained
   Apple targets before committing to a version upgrade.
2. Pin Rapier to the accepted immutable git revision (or use upstream
   when the patch is no longer necessary); regenerate Cargo.lock only
   when dependencies change. Use the same lock and Rust toolchain for
   local QA and CI. Review the dependency diff.
3. Run the KCC regressions, existing native physics tests,
   snapshot round-trip/rejection tests, and check source compatibility.
   Verify the actual native artifacts on the supported Apple targets.
   Recheck upstream test contracts rather than loosening assertions
   to conceal regressions.
4. Validate all three Apple targets sequentially on one macOS runner
   using the PR workflow. Publish only from a
   unique tag on the reviewed source revision, e.g.
   `flutter_scene_rapier-fork-0.5.2-rapier0.36.1-r1`. The tag identifies
   the **binary source**; create another tag for changed binaries. Never
   overwrite release assets under an existing tag.
5. Copy `native_binaries.json` from the matching release into
   `packages/flutter_scene_rapier/` in the consumer-package PR.
   Verify the release's `build_info.json` source SHA and Cargo.lock digest,
   and verify downloaded assets against the manifest. The configuration-only
   commit must not change the Rust sources or lock.
6. Pin consumers to the reviewed package commit and test actual downloaded
   binaries and application behavior. Record results in the PR. Keep prior
   version branches/tags for reproducibility.

## Patch registry

| Concern | Baseline / rationale | Regression and retirement |
| --- | --- | --- |
| KCC horizontal motion | Rapier 0.36.1, [upstream issue #1019](https://github.com/dimforge/rapier/issues/1019), [fork PR #2](https://github.com/zuvola-works/rapier/pull/2) | Nine KCC regressions, remove when upstream fix passes |
| Idle KCC depenetration | Rapier 0.36.1, upstream commit `6017877a` / [issue #485](https://github.com/dimforge/rapier/issues/485), [fork PR #3](https://github.com/zuvola-works/rapier/pull/3) | Solid ceiling, unobstructed escape, sensor and original #485 regressions; retire when upstream prevents new overlaps |
| Rapier shim compatibility | flutter_scene_rapier 0.5.2 / [PR #1](https://github.com/zuvola-works/flutter_scene/pull/1), soft body set and contact accessors | Native build and physics tests; retire when upstream supports the chosen Rapier |
| Snapshot namespace | ZRPS v1 for the Rapier 0.36 serialization; upstream FSRS is distinct | Reject incompatible formats, preserve live state on rejection; bump fork version only for incompatible payload changes; no migration when returning to upstream |
| Mass queries | Rapier scalar body mass, collider mass and cooked shape mass at a supplied density; synchronous refresh on density change/removal | Mass query tests, native/Wasm ABI and prebuilt provenance; retire when upstream exposes equivalent semantics |
| Distribution | Exact source and lock, fork-specific release tags and generated metadata | Apple target builds, checksums and actual consumer loading; remove when using upstream binaries again |

## Known limitations

The upstream macOS source hook can fail to load Rust proc macros with
certain Xcode/Rust/deployment-target combinations. Do not silently remove
the requested deployment target. Prefer the matching verified prebuilt;
source fallback needs separate validation on affected toolchains.
Only Apple Silicon macOS, arm64 iOS devices, and arm64 iOS simulators
are included in the release matrix. Other native targets retain the
upstream source-build fallback and are not maintained or tested by this
fork. No Wasm binaries are published; Web users must build and serve a
matching Wasm module explicitly using the existing development URL
override. Upstream Web and other platform implementation code remains
intact. Cross-build success does not replace runtime testing on devices.
