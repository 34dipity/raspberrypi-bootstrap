# Rootless app runtime

The app profile installs Podman and prepares the unprivileged app account.
The account has a POSIX login shell and no administrator group membership or sudo rules.
User lingering keeps its systemd manager available after logout and at boot.
Use the administrator account for `apps-plan` and `apps-apply`.
Use the app account for daily operations after installing the [maintenance helper](operations.md).

```sh
MISE_ENV=arm64 mise exec just@1.59.0 -- just apps-plan
MISE_ENV=arm64 mise exec just@1.59.0 -- just apps-apply
```

```sh
raspberrypi-maintenance apps-check
raspberrypi-maintenance apps-restart agent
```

App binaries stay in pinned container images.
Give each persistent app its own data volume and backup contract.
An app whose data changes every minute keeps it in memory between six-hour checkpoints, as [Pi maintenance](operations.md#journal-and-app-state-in-memory) describes.
Read `memory.stat` in the unit's cgroup before choosing its `MemoryMax`.
The first start reads image layers into the page cache, and that cache raises `MemoryPeak`.
At the limit, the kernel invokes the OOM killer only when it [can't reduce the usage](https://docs.kernel.org/admin-guide/cgroup-v2.html#memory-interface-files), and it can reclaim clean file pages.
Restart the unit once the image layers sit in the page cache, exercise its heaviest work, and size the limit above the `MemoryPeak` that `systemctl --user show` then reports.
Read the `anon` and `file` lines of `memory.stat` during that work to see how much of the usage the kernel can reclaim.
Keep credentials and destination details outside source control.
Prepare static builds on the Mac and deploy them through the [site profile](sites.md).

The app profile no longer deploys SilverBullet or Memos.
The app profile declares their unit and local export files absent.
Their container and volume removal needs an explicit native operation after stopping the services.
Existing off-device archives remain recovery checkpoints.
The NAS access inputs stay in the purpose-specific Doppler configuration recorded in machine-local inventory.
Automatic NAS backup remains unconfigured.
