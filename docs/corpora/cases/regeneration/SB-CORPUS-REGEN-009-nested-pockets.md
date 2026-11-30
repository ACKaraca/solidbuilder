# Nested pockets

| Row | Value |
|---|---|
| id | SB-CORPUS-REGEN-009 |
| corpus | kernel-regeneration |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | 28d88e9097a490daae768f7e4847e24be46625120e9e3253300ab1dc0df6a8af |

A second, smaller pocket cut into the floor of the first: cut faces on top of cut faces stay
individually named, and the first pocket's floor keeps its name with the added inner loop.

## Model script

```text
units mm
box F001 size=(100,60,30) at=(0,0,0)
box F002 size=(20,20,10) at=(40,20,20)
subtract F003 target=F001 tool=F002 keep=no
box F004 size=(10,10,5) at=(45,25,15)
subtract F005 target=F001 tool=F004 keep=no
```

## Expected topology and names

```text
bodies = 1
faces = 16
face F001:x-min planar
face F001:x-max planar
face F001:y-min planar
face F001:y-max planar
face F001:z-min planar
face F001:z-max planar
face F003:cut(F002:x-min) planar
face F003:cut(F002:x-max) planar
face F003:cut(F002:y-min) planar
face F003:cut(F002:y-max) planar
face F003:cut(F002:z-min) planar
face F005:cut(F004:x-min) planar
face F005:cut(F004:x-max) planar
face F005:cut(F004:y-min) planar
face F005:cut(F004:y-max) planar
face F005:cut(F004:z-min) planar
volume = 175500 mm^3 tolerance = 0.01
```
