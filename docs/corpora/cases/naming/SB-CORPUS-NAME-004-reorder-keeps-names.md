# Reorder keeps names

| Row | Value |
|---|---|
| id | SB-CORPUS-NAME-004 |
| corpus | upstream-edit-naming |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | f0c2c56ff471147d80234baf9ce1f563fbdbcfb49e65eba326b52d66346f0dd8 |

The second hole moves ahead of the first in the history. Names derive from feature ids, not
positions, so the topology, every name and every resolution are identical after the reorder.

## Model script

```text
units mm
box F001 size=(100,60,30) at=(0,0,0)
cylinder F002 radius=8 height=40 axis=+z at=(50,30,-5)
subtract F003 target=F001 tool=F002 keep=no
cylinder F004 radius=5 height=40 axis=+z at=(20,10,-5)
subtract F005 target=F001 tool=F004 keep=no
fillet F006 body=F001 edge=(F001:z-max,F001:y-max) radius=3
```

## References

```text
reference R1 face F003:cut(F002:side) pick=(50,38,15)
reference R2 face F006:blend(F001:z-max,F001:y-max) pick=(90,59.1213,29.1213)
```

## Scripted upstream edit

```text
edit reorder F004 before=F002
```

## Expected

```text
faces = 9
face F001:x-min planar
face F001:x-max planar
face F001:y-min planar
face F001:y-max planar
face F001:z-min planar
face F001:z-max planar
face F003:cut(F002:side) cylindrical
face F005:cut(F004:side) cylindrical
face F006:blend(F001:z-max,F001:y-max) cylindrical
resolve R1 exact F003:cut(F002:side)
resolve R2 exact F006:blend(F001:z-max,F001:y-max)
```
