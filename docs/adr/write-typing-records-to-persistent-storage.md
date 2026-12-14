---
date: 2026-12-14
status: proposed
---

# Write typing records to persistent storage

## Context

The typing practice keeps every input event, and all later analysis derives from them, so nothing can recompute a lost event.
Routine app state stays in memory between six-hour checkpoints, as the [checkpoint decision](keep-routine-state-in-memory-between-checkpoints.md) accepts.
The practice page commits at most one batch of events every two seconds while someone types, and the service writes nothing when idle.

## Decision

The unit mounts `/var/lib/apps/whole-sentence-typing` from the SD card as the database directory.
SQLite runs in write-ahead log mode with its default full synchronization, so each answered request is durable.
A power loss costs at most the events of the last two seconds of an attempt in progress.

## Alternatives

The in-memory checkpoints would lose up to six hours of practice, which can be a whole day's session.
A database on the NAS adds a network dependency to every batch.

## Consequences

The SD card takes writes only during practice.
Backup stays manual, as the [guide](../typing.md#back-up-the-records) describes.
Reconsider if the practice's writes approach the volume that moved routine state into memory.

## Confirmation

The unit test refuses the app-state dependency, and an attempt recorded before a Pi reboot appears after it.
