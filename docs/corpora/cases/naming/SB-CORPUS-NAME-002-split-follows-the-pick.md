# Split follows the pick

| Row | Value |
|---|---|
| id | SB-CORPUS-NAME-002 |
| corpus | upstream-edit-naming |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | f259e21f5152371280dc248408e646998ed656e0ff7599875c7fa3b7b417c572 |

A slot that opens on part of the top face grows until it crosses the full width and splits the top
face into two pieces. The reference with a pick resolves through the split history to the piece that
contains the pick; the wall reference survives the edit by exact name match.

## Model script

```text
units mm
box F001 size=(100,60,30) at=(0,0,0)
box F002 size=(10,40,25) at=(45,0,10)
subtract F003 target=F001 tool=F002 keep=no
```

## References

```text
reference R1 face F001:z-max pick=(80,50,30)
reference R2 face F003:cut(F002:x-max) pick=(55,20,25)
```

## Scripted upstream edit

```text
edit F002 size=(10,60,25)
```

## Expected

```text
face F001:z-max/1 planar
face F001:z-max/2 planar
resolve R1 history F001:z-max/2
resolve R2 exact F003:cut(F002:x-max)
```
