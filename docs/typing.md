# Whole-sentence typing practice

The Pi serves the typing practice to family devices over the tailnet.
The rootless service runs under the `apps` account and keeps every attempt's input events in SQLite on the SD card.
The [storage decision](adr/write-typing-records-to-persistent-storage.md) and the [route decision](adr/route-the-typing-practice-by-path.md) explain both choices.

## Install the unit

Apply the [app profile](apps.md) first.
Preview and install the unit and the data directory from the bootstrap checkout as the administrator.
The preview also lists any drift in the base and app profiles, because each profile command loads them.

```sh
mise x -- just typing-plan
mise x -- just typing-apply
```

Build the ARM64 image in the app's checkout with `just image`.
The unit expects the local tag `localhost/whole-sentence-typing:installed`, and `podman load` keeps the archive's tag.

```sh
docker tag localhost/whole-sentence-typing:candidate localhost/whole-sentence-typing:installed
docker save --output /private/path/typing.tar localhost/whole-sentence-typing:installed
```

Copy the archive to the Pi and run the following commands as `apps`.

```sh
podman load --input /private/path/typing.tar
systemctl --user daemon-reload
systemctl --user start whole-sentence-typing.service
systemctl --user is-active whole-sentence-typing.service
```

The service listens on the host at `127.0.0.1:8094`.

## Route the family address

Check `tailscale serve status` first, then mount the practice on the shared HTTPS port as the administrator.

```sh
mise x -- just typing-serve
tailscale serve status
```

The status lists `/typing/` beside the earlier mounts of port 443.
Open `/typing/` on the Pi's HTTPS name from a tailnet device.
Tailscale Serve adds the `Tailscale-User-Login` header, and each session records the practitioner's login from it.
Remove the route with `sudo tailscale serve --https=443 --set-path=/typing/ off`.

## Upgrade and roll back

Keep the running image and one previous image under fixed tags.
Tag the running container's image as previous before stopping the service, so a retry can't move the tag to a failed candidate.

```sh
podman tag "$(podman container inspect --format '{{.Image}}' whole-sentence-typing)" localhost/whole-sentence-typing:previous
systemctl --user stop whole-sentence-typing.service
podman load --input /private/path/typing.tar
systemctl --user start whole-sentence-typing.service
```

Open the practice and check an earlier attempt in today's record.
If the candidate starts but fails that check, roll back before upgrading again, so the previous tag keeps the earlier image.
The server refuses a database whose schema number differs from its own, so roll back only to an image with the same schema.
To roll back, stop the service, run `podman tag localhost/whole-sentence-typing:previous localhost/whole-sentence-typing:installed`, and start the service.
Review untagged images with `podman images --filter dangling=true` before removing them.

## Back up the records

Automatic backup isn't configured.
The running service copies the records without a stop.
Choose `データベースを保存（SQLite）` on `/typing/analysis`, or download `/typing/api/export/database`.
The service writes a consistent copy into its data directory, streams it, and removes it, so the directory needs free space for one more copy of the database.
It answers a second export that starts during the first with 409 Conflict.
Run `sqlite3 -readonly typing-records-DATE.sqlite 'PRAGMA integrity_check'` on the downloaded copy, and keep it after the check reports `ok`.

To keep the whole directory, stop the service, so SQLite folds its write-ahead log into the database, and archive the directory under a new name.
Keep the earlier archives until you copy the new one off the Pi and open it.

```sh
systemctl --user stop whole-sentence-typing.service
tar --create --gzip --file "/private/path/typing-records-$(date +%Y%m%d-%H%M%S).tar.gz" --directory ~ whole-sentence-typing
systemctl --user start whole-sentence-typing.service
```

To restore, stop the service, replace `~/whole-sentence-typing` with the archive's directory, and start the service.
To restore from a downloaded copy, stop the service, replace `~/whole-sentence-typing/typing.sqlite` with the copy, remove `typing.sqlite-wal` and `typing.sqlite-shm` beside it, and start the service.
