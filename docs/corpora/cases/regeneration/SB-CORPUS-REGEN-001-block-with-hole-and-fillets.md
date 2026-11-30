# Block with hole and fillets

| Row | Value |
|---|---|
| id | SB-CORPUS-REGEN-001 |
| corpus | kernel-regeneration |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | dc8e06c38b846834b67dfe10074efe120362ba0a0aaaf8febaec0e3f6adcd7d9 |

A block with a through hole and four fillets on the top edges keeps every name when the block length
changes: the regeneration model the [roadmap](../../../roadmap.md) names in the M0 exit criteria. No
volume is asserted because the four fillets meet at the corners.

## Model script

```text
units mm
box F001 size=(100,60,30) at=(0,0,0)
cylinder F002 radius=8 height=40 axis=+z at=(50,30,-5)
subtract F003 target=F001 tool=F002 keep=no
fillet F004 body=F001 edge=(F001:z-max,F001:x-min) radius=3
fillet F005 body=F001 edge=(F001:z-max,F001:x-max) radius=3
fillet F006 body=F001 edge=(F001:z-max,F001:y-min) radius=3
fillet F007 body=F001 edge=(F001:z-max,F001:y-max) radius=3
```

## Scripted upstream edit

```text
edit F001 size=(120,60,30)
```

## Expected topology and names

```text
bodies = 1
faces = 11
face F001:x-min planar
face F001:x-max planar
face F001:y-min planar
face F001:y-max planar
face F001:z-min planar
face F001:z-max planar
face F003:cut(F002:side) cylindrical
face F004:blend(F001:z-max,F001:x-min) cylindrical
face F005:blend(F001:z-max,F001:x-max) cylindrical
face F006:blend(F001:z-max,F001:y-min) cylindrical
face F007:blend(F001:z-max,F001:y-max) cylindrical
```
