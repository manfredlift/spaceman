# Spaceman · personal development builds

Unofficial Apple Silicon fork of [anomalyco/spaceman](https://github.com/anomalyco/spaceman).
This branch contains the automation. [dev](https://github.com/manfredlift/spaceman/tree/dev)
contains application source and the upstream MIT license. Only `mf-*` tags recorded in
`mf-state` have passed this fork's macOS checks. The initial GitHub fork copy has no such guarantee.

[Sync runs](https://github.com/manfredlift/spaceman/actions/workflows/sync.yml) ·
[Pinned patches](patches.json) · [Install, update and recover](docs/operations.md)

The workflow captures upstream dev every six hours and on automation pushes. It replays
one commit per patch, tests the resulting Git bundle on a read-only Apple Silicon runner
and atomically updates dev, a new annotated tag and a build record. There are no signing
keys in CI. Both Macs can use the upstream signed source installer. Enable automatic
installation on the personal Mac only after verifying two upgrades.

| Patch | Review | Upstream |
| --- | --- | --- |
| Borderless dialog rules | [fix/citrix-seamless](https://github.com/manfredlift/spaceman/tree/fix/citrix-seamless) | [#1010](https://github.com/anomalyco/spaceman/issues/1010) |
| Ordered displays | [feat/monitor-list](https://github.com/manfredlift/spaceman/tree/feat/monitor-list) | [#1009](https://github.com/anomalyco/spaceman/issues/1009) |

Use a scalar monitor setting until **both** Macs run the new parser. Test a real
Citrix seamless session before relying on routing or Dock activation.
