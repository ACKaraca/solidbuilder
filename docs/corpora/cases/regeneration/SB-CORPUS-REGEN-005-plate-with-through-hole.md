# Plate with through hole

| Row | Value |
|---|---|
| id | SB-CORPUS-REGEN-005 |
| corpus | kernel-regeneration |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | 10ee596e968365a3142266be3ae4940a3c80c9a45c35d95456a8249631d1110f |

A plate with a through hole keeps every name when the hole radius grows from 8 to 10 mm. Edge and
vertex counts are not asserted because the hole boundary is circular.

## Model script

```text
units mm
box F001 size=(100,60,10) at=(0,0,0)
cylinder F002 radius=8 height=30 axis=+z at=(50,30,-10)
subtract F003 target=F001 tool=F002 keep=no
```

## Scripted upstream edit

```text
edit F002 radius=10
```

## Expected topology and names

```text
bodies = 1
faces = 7
face F001:x-min planar
face F001:x-max planar
face F001:y-min planar
face F001:y-max planar
face F001:z-min planar
face F001:z-max planar
face F003:cut(F002:side) cylindrical
volume = 56858.41 mm^3 tolerance = 0.01
```
