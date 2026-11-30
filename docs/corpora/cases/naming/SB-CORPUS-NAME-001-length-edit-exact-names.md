# Length edit, exact names

| Row | Value |
|---|---|
| id | SB-CORPUS-NAME-001 |
| corpus | upstream-edit-naming |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | 0e56d0cfd3f4c19a2cb67337d2498064263e6f1f755251a73f93f1f21e43e93b |

A block with a through hole grows in length; the topology is unchanged, so both references resolve
by exact name match. The pick on the top face moves with the face: it stays inside the enlarged
face.

## Model script

```text
units mm
box F001 size=(100,60,30) at=(0,0,0)
cylinder F002 radius=8 height=40 axis=+z at=(50,30,-5)
subtract F003 target=F001 tool=F002 keep=no
```

## References

```text
reference R1 face F001:z-max pick=(90,50,30)
reference R2 face F003:cut(F002:side) pick=(50,38,15)
```

## Scripted upstream edit

```text
edit F001 size=(120,60,30)
```

## Expected

```text
resolve R1 exact F001:z-max
resolve R2 exact F003:cut(F002:side)
```
