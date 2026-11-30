# Slot merge removes the rib

| Row | Value |
|---|---|
| id | SB-CORPUS-REGEN-010 |
| corpus | kernel-regeneration |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | d4508a93a1286eeb476ee91af076399cc075d4c2a05894ebf937482438ceefbf |

Two slots leave a 5 mm rib between them: ten faces (six outer, two slot walls, two slot floors).
When the first slot grows, it swallows the rib: the walls disappear, the material above the slots
disappears with the top face, and the two slot floors overlap and merge into one floor that records
both source names. The result is a plain slab.

## Model script

```text
units mm
box F001 size=(100,60,30) at=(0,0,0)
box F002 size=(45,60,20) at=(0,0,10)
subtract F003 target=F001 tool=F002 keep=no
box F004 size=(50,60,20) at=(50,0,10)
subtract F005 target=F001 tool=F004 keep=no
```

## Scripted upstream edit

```text
edit F002 size=(60,60,20)
```

## Expected topology and names

```text
bodies = 1
faces = 6
edges = 12
vertices = 8
face F001:x-min planar
face F001:x-max planar
face F001:y-min planar
face F001:y-max planar
face F001:z-min planar
face F005:merge(F003:cut(F002:z-min),F005:cut(F004:z-min)) planar
volume = 60000 mm^3 tolerance = 0.01
```
