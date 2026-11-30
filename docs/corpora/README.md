# Regression corpora

SolidBuilder maintains two corpora that any `arc-brep` implementation must pass before it replaces
a delegated kernel operation: the **kernel regression corpus** (feature regeneration cases) and the
**naming regression corpus** (upstream-edit naming cases). Both are specified here and stored as
small text case files under this folder. The role of the corpora in kernel replacement is
[geometry kernel](../architecture/geometry-kernel.md); the naming rules they check are
[persistent naming](../architecture/feature-history.md) and [ADR 0002](../adr/0002-persistent-naming.md);
the two-tier geometry decision is
[suite ADR-0003](https://github.com/ACKaraca/arc-suite/blob/main/docs/adr/0003-geometry-owned-api-two-tiers.md).

Status of the corpora: the format below is fixed and the listed cases exist; the corpora grow case
by case. A case is admitted when it is small, hand-checkable, deterministic and adds a failure mode
no other case covers. Target sizes for kernel readiness are 50 regeneration cases and 30 naming
cases. No runner exists yet: the corpora are reviewed data until the first `arc-brep` implementation
is available (see [Runner and continuous integration](#runner-and-continuous-integration)).

## Why two corpora

| Corpus | Each case | Passes when |
|---|---|---|
| Kernel regeneration | A model script, optional scripted upstream edits, and the expected topology and persistent names after full regeneration | The regenerated bodies, face counts, face names and optional volume match the expected block exactly, on one and many threads |
| Upstream-edit naming | A model script, declared persistent references, one scripted upstream edit, and the expected resolution of every reference | Every reference resolves to the intended entity or is reported broken; no reference resolves to a wrong entity |

The naming corpus carries the release target of
[feature history](../architecture/feature-history.md): at least 99 percent of references in
scripted upstream edits resolve to the intended entity, the rest are reported broken, and a wrong
resolution is a release-blocking defect.

## Layout

```text
docs/corpora/
  README.md                 this specification
  cases/
    regeneration/           kernel regeneration cases
    naming/                 upstream-edit naming cases
```

Every case is one Markdown file named `<id>-<short-title>.md`, with the permanent case id from the
index below. Case ids are permanent and never reused; a deleted case keeps its id reserved.

## Case file structure

````markdown
# <Case title>

| Row | Value |
|---|---|
| id | SB-CORPUS-REGEN-002 |
| corpus | kernel-regeneration |
| format | 1 |
| owner | ACKaraca |
| license | Apache-2.0 |
| checksum | <sha256 hex> |

One or two sentences: what this case proves and why it is hand-checkable.

## Model script

```text
<one statement per line, see below>
```

## References                     (naming cases only)

```text
<reference statements, declared on the un-edited model>
```

## Scripted upstream edit        (cases with edits)

```text
<edit statements>
```

## Expected                       (naming cases)

```text
<expected resolution per reference>
```

## Expected topology and names    (regeneration cases)

```text
<expected counts, face names and optional volume>
```
````

Required metadata rows in every case file: `id`, `corpus`, `format`, `owner`, `license`, `checksum`.
The `corpus` row is `kernel-regeneration` or `upstream-edit-naming`.
`owner` is the accountable party; `license` is the license of the case data; `format` is the version
of this specification the file follows (currently 1). The corpora contain only original
constructions written for this repository; third-party sample models are never used.

### Checksum

The `checksum` row carries the SHA-256 digest of the **case body**: the UTF-8 bytes of the file from
the first character of the `## Model script` heading line to the end of the file, with CRLF
normalized to LF. Everything the runner consumes is therefore covered; title and metadata changes
do not invalidate the checksum. Recompute it after every body edit:

```sh
python -c "import hashlib,sys; d=open(sys.argv[1],'rb').read().replace(b'\r\n',b'\n'); i=d.index(b'## Model script'); print(hashlib.sha256(d[i:]).hexdigest())" <case-file>
```

## Model script

One statement per line; blank lines and lines starting with `#` are comments. Statements evaluate in
order. A statement may only use the outputs of statements before it. Scripts have no control flow
and no randomness; the same script always produces the same model.

| Statement | Form | Creates |
|---|---|---|
| Units | `units mm` | Lengths in the script are millimetres; the runner converts to metres ([suite ADR-0008](https://github.com/ACKaraca/arc-suite/blob/main/docs/adr/0008-units-precision-and-coordinates.md)). The only allowed unit is `mm` in format 1 |
| Box | `box <F> size=(dx,dy,dz) at=(x,y,z)` | A rectangular solid from `at` to `at+size` |
| Cylinder | `cylinder <F> radius=<r> height=<h> axis=<+z|-z> at=(x,y,z)` | A cylinder with its start cap at `at`, extruded along `axis` |
| Profile | `profile <P> points=(x,y),(x,y),...` | A closed polyline in the xy plane; its segments are named `S1`, `S2`, ... in order |
| Extrude | `extrude <F> profile=<P> distance=<d> axis=+z at=(x,y,z)` | A solid from the profile placed at `at`, extruded along +z |
| Union | `union <F> targets=<F>,<F>` | One body from the given bodies |
| Subtract | `subtract <F> target=<F> tool=<F> keep=<yes|no>` | The target minus the tool |
| Intersect | `intersect <F> targets=<F>,<F>` | The common volume of the given bodies |
| Fillet | `fillet <F> body=<F> edge=(<face>,<face>) radius=<r>` | One blend face replacing the edge shared by the two named faces |

`<F>` is a feature id: `F` followed by three digits (`F001`...), unique in the case, permanent and
position-independent. Coordinates are millimetres; a cylinder that crosses the target's face creates
a through feature, one that does not creates a pocket. A failed statement aborts the case with the
statement's id and a typed cause.

## Persistent names in cases

Expected names are written in the corpus notation, a direct spelling of the naming model in
[feature history](../architecture/feature-history.md): a name is a feature id, a role, and the
generating inputs. The runner compares names structurally (same feature, role and ordered inputs),
not as strings.

| Created by | Name | Meaning |
|---|---|---|
| Box | `F:x-min`, `F:x-max`, `F:y-min`, `F:y-max`, `F:z-min`, `F:z-max` | The face on that axis side |
| Cylinder | `F:side`, `F:start`, `F:end` | Lateral face, start cap, end cap |
| Extrude | `F:side(P:S<n>)`, `F:cap-start`, `F:cap-end` | Side face swept by that profile segment; the two caps |
| Boolean cut | `F:cut(T:<face>)` | The face the tool face produced in the target |
| Coplanar merge | `F:merge(<face>,<face>,...)` | A boolean merged overlapping coplanar boundary faces into one; the result records all source names, in script order |
| Fillet | `F:blend(<face>,<face>)` | The blend face for the edge between the two faces, inputs in statement order |
| Split | `<name>/<n>` | A split piece of `<name>`; pieces are numbered from 1 by centroid, ordered by x, then y, then z |

Rules the cases rely on:

- A subtract keeps the target face names; faces of the tool that lie outside the target are
  removed; a cut face that replaces target boundary carries the tool face that produced it.
- A union of overlapping coplanar boundary faces records a `merge` with all source names; the
  merging feature is the boolean that performed the merge.
- A profile edit maps segments to the previous profile by coincident geometry (same endpoints,
  either direction); an added segment takes the next unused segment number of that profile, and a
  removed segment's faces disappear.
- Faces survive trimming, added inner loops and role-preserving edits unchanged; a feature edit
  never renumbers names.
- Format 1 asserts face names; edge and vertex names exist but are not asserted.

## Scripted upstream edits

An edit statement changes the model; the model then regenerates fully before expectations are
compared.

| Statement | Form | Effect |
|---|---|---|
| Parameter edit | `edit <id> <parameter>=<value> ...` | Replaces parameters of one statement (`size`, `at`, `radius`, `points`) |
| Reorder | `edit reorder <F> before=<F>` | Moves one statement to just before another; dependencies must stay ordered |

## References

Naming cases declare the persistent references they track, on the un-edited model:

| Statement | Form | Meaning |
|---|---|---|
| Reference | `reference <R> face <name> pick=(x,y,z)` | A persistent reference to a face, with the pick location on the face |
| Reference without pick | `reference <R> face <name>` | A persistent reference without a pick location (an input that addresses the face as a whole) |

`<R>` is `R` followed by three digits, unique in the case. A pick point lies on the named face
within the modeling tolerance.

## Expected blocks

Regeneration cases assert the regenerated state; naming cases assert the resolution of every
declared reference and may also assert topology lines.

| Line | Form | Asserts |
|---|---|---|
| Bodies | `bodies = <n>` | Number of solids |
| Faces | `faces = <n>` | Number of faces per body; when present, exactly one `face` line must exist per expected face |
| Face | `face <name> <planar\|cylindrical>` | The named face exists with that surface type |
| Edges | `edges = <n>` | Edge count; only asserted when no circular boundary is involved |
| Vertices | `vertices = <n>` | Vertex count; same restriction |
| Volume | `volume = <v> mm^3 tolerance = <t>` | Total volume within `t` (default 0.01 mm^3) |
| Resolved exactly | `resolve <R> exact <name>` | The reference resolved by exact name match |
| Resolved through history | `resolve <R> history <name>` | The reference resolved through split or merge history, by pick location or mapping |
| Broken | `broken <R> <missing\|ambiguous>` | The reference was reported broken: the entity is gone, or several candidates remain and none can be chosen |

Case rules:

- Every declared reference must appear in the expected block; any other outcome fails the case.
- A reference that resolves to any entity other than the expected one fails the case and is a
  release-blocking defect ([feature history](../architecture/feature-history.md)).
- Comparison conventions: a full-circle boundary is one closed edge and carries no vertices; the
  runner normalizes kernel representations to the conventions in this specification before
  comparing. Regeneration results must be identical on one and many threads.

## Case index

### Kernel regeneration corpus

| Case | File | Asserts |
|---|---|---|
| SB-CORPUS-REGEN-001 | [block with hole and fillets](cases/regeneration/SB-CORPUS-REGEN-001-block-with-hole-and-fillets.md) | A block with a through hole and four top fillets keeps every name when the block length changes |
| SB-CORPUS-REGEN-002 | [plain box](cases/regeneration/SB-CORPUS-REGEN-002-plain-box.md) | The full name set and exact counts of a primitive |
| SB-CORPUS-REGEN-003 | [L-block by union](cases/regeneration/SB-CORPUS-REGEN-003-l-block-by-union.md) | Overlapping coplanar faces merge and record both source names |
| SB-CORPUS-REGEN-004 | [rectangular pocket](cases/regeneration/SB-CORPUS-REGEN-004-rectangular-pocket.md) | Cut faces carry the tool faces that produced them |
| SB-CORPUS-REGEN-005 | [plate with through hole](cases/regeneration/SB-CORPUS-REGEN-005-plate-with-through-hole.md) | Names survive a radius change of a hole |
| SB-CORPUS-REGEN-006 | [box intersection](cases/regeneration/SB-CORPUS-REGEN-006-box-intersection.md) | An intersection keeps the source names of surviving faces |
| SB-CORPUS-REGEN-007 | [merging holes](cases/regeneration/SB-CORPUS-REGEN-007-merging-holes.md) | Two holes that merge into one pocket keep both side face names |
| SB-CORPUS-REGEN-008 | [fillet radius edit](cases/regeneration/SB-CORPUS-REGEN-008-fillet-radius-edit.md) | A fillet keeps its name when its radius changes |
| SB-CORPUS-REGEN-009 | [nested pockets](cases/regeneration/SB-CORPUS-REGEN-009-nested-pockets.md) | Cut faces on top of cut faces stay individually named |
| SB-CORPUS-REGEN-010 | [slot merge removes the rib](cases/regeneration/SB-CORPUS-REGEN-010-slot-merge-removes-the-rib.md) | A growing slot removes faces and merges two floors that then record both sources |

### Naming corpus

| Case | File | Asserts |
|---|---|---|
| SB-CORPUS-NAME-001 | [length edit, exact names](cases/naming/SB-CORPUS-NAME-001-length-edit-exact-names.md) | References survive a topology-keeping dimension change by exact name match |
| SB-CORPUS-NAME-002 | [split follows the pick](cases/naming/SB-CORPUS-NAME-002-split-follows-the-pick.md) | A split reference resolves to the piece containing the pick location |
| SB-CORPUS-NAME-003 | [removed profile segment](cases/naming/SB-CORPUS-NAME-003-removed-profile-segment.md) | A removed segment's faces disappear; their references break and are reported |
| SB-CORPUS-NAME-004 | [reorder keeps names](cases/naming/SB-CORPUS-NAME-004-reorder-keeps-names.md) | Reordering features changes no name and no resolution |
| SB-CORPUS-NAME-005 | [split without pick](cases/naming/SB-CORPUS-NAME-005-split-without-pick.md) | A split reference without a pick is ambiguous and reported broken, never guessed |

## Runner and continuous integration

This section is a plan; no runner code exists in this repository and none is written until the
first `arc-brep` implementation is available from `arc-core`. Until then the corpora are reviewed
data, and this document is the only artifact of this work.

The runner, when it is written:

1. Reads every case file, validates the metadata rows and verifies the checksum.
2. Builds the model through `arc-brep` operations, in script order, applying the naming of each
   operation as the kernel returns it.
3. Applies the scripted upstream edits and regenerates the model; regeneration runs once
   single-threaded and once with the multi-threaded scheduler, and both results must match exactly
   ([feature history](../architecture/feature-history.md)).
4. Compares topology, names and reference resolutions against the expected block, using the
   comparison conventions above, and produces per-case results with failure causes.
5. Publishes the pass rate: the share of passing cases per corpus and, for the naming corpus, the
   share of references that resolved to the intended entity.

In continuous integration the corpus runs headless as a job of this repository, on every pull
request that touches the corpus, `arc-core` or a modeling crate, and on demand. The job publishes
the pass rates as its summary; a change that lowers a pass rate is rejected
([ADR 0002](../adr/0002-persistent-naming.md)). Passing both corpora is the condition for replacing
a delegated kernel operation with a native one
([suite ADR-0003](https://github.com/ACKaraca/arc-suite/blob/main/docs/adr/0003-geometry-owned-api-two-tiers.md)).

Where the runner lives (an `xtask` command in this repository, or a dedicated crate) is decided when
`arc-brep` lands; this document only fixes what it must do.

## Adding a case

- Check the index for an existing case with the same failure mode; a new case must add one.
- Keep the model small enough that the expected block is hand-checkable: counts, names and volumes
  that a person can verify without a kernel.
- Original content only, no third-party models, no external files, no assets
  ([clean room](https://github.com/ACKaraca/arc-suite/blob/main/docs/engineering/clean-room-policy.md)).
- Fill every metadata row, recompute the checksum, and add the case to the index in this file.
- Case ids are permanent: never reuse or renumber one.
