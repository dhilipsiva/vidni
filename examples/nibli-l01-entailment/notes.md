# What the Shelf Notes Prove

**Neuro-Symbolic Lesson 7 · L01**

Maya needs a bulb for the hallway lamp. From two notes and a household rule she can establish that the first box holds a spare. Two possible shelves give different answers about the second box’s tag. The self-contained vertical cut is *The Box Without a Red Tag*.


## Revision · 2026-12-15

Five narration lines and the Short changed after a fresh review, where a first-time reader lost
the thread at the closed-world lines:

- `l01-closed-05` to `-07` now say what the closed-world assumption assumes (a
  policy for missing records: what the records don't establish counts as not so)
  and that the TRUE for "no tag" describes the records, not every possible shelf.
- `l01-reasoner-01` says what makes a reasoner sound, as the card does.
- `l01-encoding-01` no longer says the playground calls a box a bin; we chose the name.
- After the third accuracy check: `l01-encoding-01` no longer says any one-word name would do (`This` and `Me` collide with pronouns; a lowercase name is refused).
- After the second accuracy check: `l01-shelf-04` says which spare each note and the rule point to.
- After the second reader gate: `l01-closed-09` says the assumption treats the records as complete and so rules out World A (a reader stumbled on “World A breaks it”); `l01-encoding-01` says any one-word name would do; `l01-closed-01` says “true entries” for the undefined “positive entries”.
- After the first reader gate (two fresh readers both asked whether the engine is unsound): `l01-closed-07` says the true answer for “no tag” doesn't follow from the notes alone, and the new `l01-closed-09` says it rests on the closed-world assumption, which World A breaks; with that assumption among the premises only the smallest world is left. `l01-reasoner-01` says what a reasoner is and drops “that promise”; `l01-shelf-04` says which second box the rule points to; `l01-encoding-01` gives each box a one-word name instead of renaming it.
- The Short states the tempting claim early, drops the third box, says the general point (a red tag tells you there's a spare; a spare doesn't tell you there's a red tag) and pays off the lamp. A cold reader had lost it: the claim came only at the end.

The labels "Positive tag lookup" and "Negated claim", added to the negation card on
2026-12-14 and never drawn, are dropped with their targets `positive` and
`negative`: the card shows the real playground output as before. The reasoner card
now shows soundness only, matching the narration, and the forward card lists all
three starting statements. `build/art.py` and `build/story.tsv` were brought up to
date and every card regenerated; only `forward.svg` and `assurance.svg` changed.
Every highlight target resolves to one element of its card. The playground
captures are still those of 2026-11-23; recapture them when the playground is
redeployed, and measure all targets again before rendering. The repaired playground of
2026-12-15 (uncommitted in the engine until the owner commits it) words three of them
differently: `derived.svg` shows the old Why line “Because bin1 members redtagbins, bin1
members sparebins.” (now “Because Bin1 is a member of RedTagBins, Bin1 is a member of
SpareBins.”); `absence.svg` shows the old structural Why for the not claim (now “Because
nothing known establishes the negated statement.” with the closed-world note, which
`l01-closed-06` still describes); and `build/playground/tag-missing.txt` reads “…that
member.member(bin2).” (now a claim-named sentence). No narration line depends on the
old wording.

## Writing revision · 2026-12-14

This is the current writing package. The 2026-11-23 media below are historical
review cuts of the earlier script. They do not validate this revision’s audio,
geometry, highlight timing or runtime. No revised video has been rendered.

The central goal remains entailment and one counterexample. Completeness and
search budgets move to Lesson 24 and the later search lesson; layered absence
tests move to the negation lesson. The source table in the course tracker retains
those obligations at their new teaching destinations.

The negation scene preserves the real playground output and adds two separately
measured text labels outside the capture: “Positive tag lookup: unsupported” and
“Negated claim: TRUE under the closed-world assumption”. Their new targets are
`positive` and `negative`; no rectangle or timing is inferred from text length.
The embedded artwork source below is updated for the next production rebuild.
Regenerate assets and measure all targets before rendering. The old scene bytes
and old cue receipts cannot certify these changed layouts.

The Short now says that the notes and rule establish the bulb’s presence; the
rule does not physically place a bulb in a box. Human review remains pending.

## Script and recording sheet

<a id="l01-shelf"></a>
### Two notes on a shelf

Maya needs a spare light bulb for the hallway lamp. Above the tool drawer are three closed boxes and a card left by the person who packed them.

The first note says box one has a red tag. The second says box two holds a spare bulb.

The card also gives the household rule. Every box with a red tag holds a spare bulb. The family put those tags on to help people find a replacement.

Now box one has the tag named in the rule. The second note already points Maya to a spare in box two. Following the rule from box one’s tag points her to a second spare, in box one.

These starting statements are the premises. Just as with the parcel shop's rule, a box that meets the condition gets the conclusion.

It's tempting to add that box two has a red tag. After all, the second note already says there's a bulb inside. That step goes the other way.

| Line | Scene | Words that bring up the outline |
|---|---|---|
| l01-shelf-01 | shelf | “spare light bulb” → lamp |
| l01-shelf-02 | shelf | “box one has a red tag” → tag · “box two holds a spare bulb” → spare |
| l01-shelf-03 | shelf | “Every box with a red tag” → rule |
| l01-shelf-04 | forward | “box one has the tag” → start · “a second spare” → end |
| l01-shelf-05 | forward | “starting statements” → givens |
| l01-shelf-06 | forward | “box two has a red tag” → tempt |

<a id="l01-worlds"></a>
### Two ways the shelf could be

These two tables show ways the shelf could be arranged. World A is on the left. World B is on the right. Each describes all three boxes.

Each row tells us whether that box has a red tag and whether it holds a spare bulb. True means yes. False means no.

In both tables, box one has a tag, as the first note says. In both, box one holds a spare, as the rule requires.

Both tables also say box two contains a bulb. They agree on every premise. For this shelf, a world means one complete way of filling in those cells.

If box one had its tag but was empty, that shelf would break the household rule. We'd have to cross it off the list of possible worlds.

Box one holds a spare in every world that fits the premises. When a claim survives every way of keeping the premises true, we say the premises entail it. That's entailment.

| Line | Scene | Words that bring up the outline |
|---|---|---|
| l01-worlds-01 | worlds | “World A” → ahead · “World B” → bhead |
| l01-worlds-02 | worlds | “red tag” → heads · “spare bulb” → bulbs |
| l01-worlds-03 | worlds | “box one has a tag” → one-tags · “box one holds a spare” → one-spares |
| l01-worlds-04 | worlds | “box two contains a bulb” → two-spares |
| l01-worlds-05 | universal | “box one had its tag” → required · “empty” → breach |
| l01-worlds-06 | universal | “every world that fits the premises” → every |

<a id="l01-exception"></a>
### One counterexample

The second box gets two different tag entries. There's a bulb in both versions of the shelf, exactly as the note says.

In world A, box two has a red tag. In world B, someone tucked a bulb into a plain box. The household never promised to tag every spare.

World B gives us one counterexample. Every premise holds there, and the claim that box two has a red tag fails. That settles whether the claim follows.

A tag on box two is still possible. World A shows that. To establish the tag from these premises, Maya would need it to appear in every allowed world.

| Line | Scene | Words that bring up the outline |
|---|---|---|
| l01-exception-01 | compare | “two different tag entries” → both · “bulb in both” → spares |
| l01-exception-02 | compare | “In world A” → yes · “In world B” → no |
| l01-exception-03 | compare | “one counterexample” → no |
| l01-exception-04 | compare | “still possible” → yes |

<a id="l01-reasoner"></a>
### What a proof promises

A reasoner is a program that draws conclusions from premises. It's called sound when every conclusion it draws follows from them. From these notes and the household rule, a sound reasoner can derive the spare in box one. It never concludes that box two has a tag.

Our shelf claim needs one rule step. The tag record and the rule together support the spare in box one. No extra note about that spare was needed.

A true result gives Maya a proof of the claim under the assumptions in use. The person at the shelf still has a different job.

They can check whether the note names the right box and whether someone took the last bulb yesterday. A rule can be applied correctly to an old note.

They can also check whether a note went missing, and whether the rule entered in the computer says the same thing as the card. Each of those checks needs evidence outside the proof.

| Line | Scene | Words that bring up the outline |
|---|---|---|
| l01-reasoner-01 | assurance | “called sound” → sound |
| l01-reasoner-04 | assurance | “one rule step” → bound |
| l01-reasoner-05 | shelf-check | “proof of the claim” → proof |
| l01-reasoner-06 | shelf-check | “right box” → accuracy · “last bulb” → fresh |
| l01-reasoner-07 | shelf-check | “note went missing” → missing · “same thing as the card” → translation |

<a id="l01-encoding"></a>
### The shelf in Nibli

In the playground, we give each box a one-word name that starts with a capital letter, and we chose bins. Bin one is our box one. Putting it on the red tag list is how we'll record the first note.

The word member is the predicate name. It expresses the relationship between a box and the list it belongs to. The box comes first.

The second note puts bin two on the list of boxes with spares. These lines record what Maya was given. A claim goes into a separate field for evaluation.

The rule starts with a box on the red tag list and puts that same box on the spare list. The repeated variable keeps the box the same on both sides.

Maya evaluates the claim that box one holds a spare. It returns true. The playground shows where that answer came from.

The explanation goes from the red tag to the spare. This is the same step that worked in every allowed version of the shelf.

| Line | Scene | Words that bring up the outline |
|---|---|---|
| l01-encoding-01 | syntax | “Bin one” → bin · “red tag list” → set |
| l01-encoding-02 | syntax | “word member” → pred · “list it belongs to” → set |
| l01-encoding-03 | syntax | “second note” → other |
| l01-encoding-04 | kb | “red tag list” → cond · “spare list” → cons |
| l01-encoding-05 | derived | “box one holds a spare” → claim · “returns true” → badge |
| l01-encoding-06 | derived | “red tag” → basis · “spare” → conclusion |

<a id="l01-closed"></a>
### The world the engine uses

Start with the two written facts. Add the spare that the rule forces for box one. Those are all the true entries we need for this example.

The result is the smallest world that fits the shelf notes. Every true entry here is required. Any extra tag or bulb would be an addition.

The claim that box two has a tag returns false. The claim that box three holds a spare is also false in this run. The records support neither claim.

The playground is answering from that smallest world. Our world A can still have a tag on box two, even though the engine couldn't establish it from the notes.

The little wave in front of a claim means not. This claim says that box two has no red tag. The playground returns true.

The explanation names the closed-world assumption. It's a policy for missing records: whatever the records don't establish counts as not so. No record gives box two a tag, so the claim that it has none comes back true.

So this true answer doesn't follow from the notes alone. World A still fits the notes, and in World A box two has a tag.

The answer also rests on the closed-world assumption. That assumption treats the records as complete, so it rules out World A: no record gives box two a tag. With the assumption added to the premises, only the smallest world is left, and there the claim holds.

| Line | Scene | Words that bring up the outline |
|---|---|---|
| l01-closed-01 | smallest | “two written facts” → facts · “Add the spare” → forced |
| l01-closed-02 | smallest | “smallest world” → minimal |
| l01-closed-03 | missing | “returns false” → tag-result · “also false” → third-result |
| l01-closed-04 | missing | “world A” → other |
| l01-closed-05 | absence | “little wave” → tilde · “returns true” → badge |
| l01-closed-06 | absence | “closed-world assumption” → closed |
| l01-closed-07 | absence | “World A still fits” → worlds |
| l01-closed-09 | absence | “closed-world assumption” → closed · “rules out World A” → worlds |

<a id="l01-extra"></a>
### One new note

Now Maya finds one more note. It says box two has a red tag. The second knowledge base contains the original rule and both earlier notes, plus this one.

The tag claim is now true because the new note supplies it directly. The negation is false because the engine has the very evidence it was missing.

The spare in box one still follows by the same rule. What changed was the record for box two. Maya never had to move a bulb to change the engine's answer.

| Line | Scene | Words that bring up the outline |
|---|---|---|
| l01-extra-01 | changed | “one more note” → entry |
| l01-extra-02 | changed | “tag claim is now true” → tag-after · “negation is false” → neg-after |
| l01-extra-03 | changed | “spare in box one” → one-after |

<a id="l01-stamp"></a>
### A date stamp in a library book

A reading club has a similar rule. Every book that's checked out has a date stamp on the slip inside its cover. Maya opens a book and sees a stamp.

The book could have been returned yesterday. The mark from an older loan would still be on the slip, and every book currently on loan could still have its stamp.

That returned book is a counterexample to the claim that the stamp establishes a current loan. The club's current loan record could tell Maya who's borrowing the book today.

Back on the shelf, box two's tag reads false and its bulb reads true in this table. The original facts and the household rule all hold together here.

That's why one counterexample settles it. The spare in box one follows from the premises. A tag on box two takes an extra piece of evidence. Next we'll look closely at rule direction, and why a one-way rule runs forward without running backward.

| Line | Scene | Words that bring up the outline |
|---|---|---|
| l01-stamp-01 | book | “checked out” → checked · “date stamp” → stamp |
| l01-stamp-02 | book | “returned yesterday” → returned · “older loan” → old |
| l01-stamp-03 | book | “returned book” → returned · “current loan record” → current |
| l01-stamp-04 | closing | “false” → tag · “true” → spare |
| l01-stamp-05 | closing | “one counterexample” → why |

<a id="l01-short-story"></a>
### Standalone Short · The Box Without a Red Tag

The hallway lamp needs a bulb. The household rule says every box with a red tag holds a spare bulb.

A note says the first box has a red tag, so by the rule it holds a spare. Another note says the second box holds a spare. It's tempting to say the second box must have a red tag too.

Here is one shelf that fits everything we know. The second box is plain, with a bulb inside. The first box has its tag and its bulb.

Every tagged box holds a spare, so the rule holds, and so do both notes. Yet the second box has no tag.

That one shelf is a counterexample. A red tag tells you there's a spare. A spare doesn't tell you there's a red tag. For the lamp, either box will do.

| Line | Scene | Words that bring up the outline |
|---|---|---|
| l01-short-story-01 | short-shelf | “hallway lamp” → hall · “every box with a red tag” → notice |
| l01-short-story-02 | short-shelf | “first box has a red tag” → first · “second box holds a spare” → second |
| l01-short-story-03 | short-world | “second box is plain” → tag · “a bulb inside” → bulb · “first box has its tag” → first |
| l01-short-story-04 | short-world | “Every tagged box” → rule |
| l01-short-story-05 | short-world | “a counterexample” → end |

## Replaying the shelf

The first knowledge base contains the rule and two notes. These are the three original inputs from the shelf card. Check the encoding in the playground, then enter one claim at a time in its separate evaluation field.

```text
all $b: member($b, RedTagBins) -> member($b, SpareBins).
member(Bin1, RedTagBins).
member(Bin2, SpareBins).
```

For the second knowledge base, add this entry to the first three and review its encoding.

```text
member(Bin2, RedTagBins).
```

| Claim entered in the playground | First knowledge base | With the new note |
|---|---|---|
| `member(Bin1, SpareBins).` | TRUE, derived from the tag and rule | TRUE, same derivation |
| `member(Bin2, RedTagBins).` | FALSE, the tag cannot be derived | TRUE, the tag is given |
| `member(Bin3, SpareBins).` | FALSE, there is no supporting entry | Outside the seven demonstrated evaluations |
| `~member(Bin2, RedTagBins).` | TRUE, the explanation identifies the closed-world assumption | FALSE, the tag is recorded |

The predicate name `member` expresses a relationship between a box and a list. The lists stand for a physical tag and a bulb in that box. Interpreting an entry requires knowing this convention. The current browser uses the verb “members” in its explanation and lowercases some names. The video uses the actual browser text and explains the movement from the tag list to the spare list. The host uses “is a member of” in its explanation. [Original engine sessions and predictions](../../../nibli/book/editorial/youtube-course/fixtures/L01/notes.md) · [New host transcripts and checks](build/fixtures/results.json) · [Bundled playground captures](build/playground/receipt.json)

### The shelf tables

Each world gives the six cells a truth value. The household's rule forbids TRUE for a tag alongside FALSE for a bulb in the same row. The written facts require the tag in row one and the bulb in row two. This leaves six of the 64 assignments. All six contain a bulb in box one. Three have a tag on box two and three do not. Worlds A and B illustrate the difference with all other cells held fixed. The short illustrates world B on its own. [Enumerated worlds](build/fixtures/worlds.json)

| Box | World A · Tag | World A · Bulb | World B · Tag | World B · Bulb |
|---|---|---|---|---|
| 1 | TRUE | TRUE | TRUE | TRUE |
| 2 | TRUE | TRUE | FALSE | TRUE |
| 3 | FALSE | FALSE | FALSE | FALSE |

World B is also the least positive shelf satisfying this program. A positive cell in B stays true in every allowed shelf. Nibli accepts the negated tag claim about box two under its closed-world interpretation. World A illustrates why the original open premises leave that claim undecided. The second knowledge base excludes B by recording an observed tag. The library example applies the same counterexample test using a stamp from a returned loan. The May date in the drawing is fictional.

### Coverage and sources

| Course checkpoint | Where it is taught |
|---|---|
| LF.01 and APP-G.01 | Two complete tables, the all-world test and a specific counterexample. The smallest-world and negation scenes explain Nibli's closed-world choices. |
| CH02.06 and APP-E.02 | Soundness in this one-step example. Completeness, the premise-only helper and bounded search are developed in the revised logic-map/search lessons. The narration separates note accuracy, currency, coverage and faithful encoding. |
| CH06.08 | A negative claim can succeed through absence under the selected assumption. The before-and-after evaluations show exactly what changes. |
| CH07.02 | Apply the tag rule forward. World B provides a direct counterexample to its converse. The next full lesson develops rule direction. |

The mathematical account of proof procedures and the least model is also available in Poole and Mackworth’s published textbook. The engine’s guarantee applies under the selected semantics with a correct implementation. Its bounded search claim concerns nonrecursive rules and a proof within the depth limit. The one-step shelf example fits that scope. [Poole and Mackworth, section 5.3](https://www.artint.info/3e/html/ArtInt3e.Ch5.S3.html) · [Nibli’s guarantees at the checkout used for production](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/GUARANTEES.md) · [Nibli KR language](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/NIBLI_KR.md)

The original expectations preceded this run. The first historical pass of the second fixture led to an additional wording check, as documented in its expectation file. The new host transcripts include the final quit prompt. All seven verdicts match the prior shelf results on both materialization profiles. The independent browser replay uses the local site bundle, Chromium at scale three, and the browser's own evaluations. Each embedded excerpt contains its original PNG. Its measured text rectangles are bound to the exact PNG hash. The scene diagrams use text and table cells measured in the SVG document Vidni renders. [Host input hashes](build/fixtures/input-manifest.json) · [Browser capture receipts](build/playground/receipt.json)

<a id="synthetic-review"></a>
## Synthetic-voice review · 2026-11-23

| Cut | Runtime | Frame size | Recording lines | Timed highlights | Captions | Measured loudness |
|---|---|---|---|---|---|---|
| [Main](build/cues/full/long-draft.review.mp4) | 7:05.329 | 1920 × 1080 | 45 | 68 | 116 | -14.1 LUFS |
| [The Box Without a Red Tag](build/cues/full/short-draft.review.mp4) | 0:51.714 | 1080 × 1920 | 5 | 10 | 13 | -14.2 LUFS |

### Main chapters

- 00:00 Two notes on a shelf
- 00:51 Two ways the shelf could be
- 01:48 One counterexample
- 02:28 What a proof promises
- 03:39 The shelf in Nibli
- 04:32 The world the engine uses
- 05:47 One new note
- 06:17 A date stamp in a library book

### Review evidence

Both MP4s carry Vidni's review label and use the local synthetic voice. Each H.264/AAC file decoded from beginning to end. The two subtitle sidecars match each cut's timeline. All 78 outlines remain visible for at least three seconds on the encoded frames. In the Short the outline around the note about the bulb in box two moves to the corresponding table cell as the scene changes. No speech gap was added for that hold. [Media checks](build/review/media-checks.json) · [Advisory timings](build/review/advisory-timing-evidence.json)

The line and phrase waveforms matched at their expected positions in the encoded videos. The 244 frame checks examined the QUINE outlines at their measured positions. The speech check rated all 50 lines above the review threshold. The technical vocabulary was also checked against both public engine contracts. The manuscript screen found zero shared twelve-word windows and zero qualifying six-word windows. Owner review of both draft cuts and learner feedback are pending. [Main frame and audio checks](build/review/independent/long-encoded.json) · [Short frame and audio checks](build/review/independent/short-encoded.json) · [Main phrase comparison](build/review/independent/long-timing.txt) · [Short phrase comparison](build/review/independent/short-timing.txt) · [Speech](build/hear.log) · [Originality](build/narration-originality.log)

At 360 pixels wide, the Short’s table fills the available illustration band, with the episode branding above and the captions below. The table uses the words TRUE and FALSE in every value cell. At the scene transition, the outline moves from “Box 2 holds a spare” to that same fact in the table. [Phone-size setup](build/review/phone-5.jpg) · [Phone-size table](build/review/phone-26.jpg)

An independent pass transcribed the audio extracted from each delivered MP4 and located the 68 main phrases and ten Short phrases. The largest distance between an outline's start and the recognizer's first token center was 0.22 seconds in the main and 0.14 seconds in the Short. For “box one has a tag,” a five-millisecond waveform measurement placed the start after the audible pause following “tables.” Some isolated clips produced recognition variants such as “bolt” for “bulb” and digits for spoken numbers. The alignment records preserve those variants. Vidni keeps the script as the caption text. [Measured onset](build/review/acoustic-edges.json) · [Local recognition variants](build/review/recognition-substitutions.json)

Both videos have their MP4 index ahead of the media payload for progressive playback. Their byte hashes match the diagnostic receipts. [Main receipt](build/cues/full/long-draft.review.json) · [Short receipt](build/cues/full/short-draft.review.json)

<a id="reproduction"></a>
## Reproducing this review

The editable project is `vidni.toml`. Vidni keeps its generated artwork, captures, local review evidence and media under `build/`. The expandable blocks preserve the production sources when that directory is regenerated. Restore each block at the path in its heading. The host, site bundle, local speech models, fonts and Chromium version are identified in the evidence above. For a fresh replay in the pinned Vidni shell, run the shelf fixture checker and the browser capture, generate the scene illustrations, then validate before rendering. The writing metadata is rebuilt from the editable TOML.

```sh
p=examples/nibli-l01-entailment
export VIDNI_ASSISTANT=1 VIDNI_VOICES="$VIDNI_PINNED_VOICES"
mkdir -p "$p/build/fixtures" "$p/build/review/independent"
python3 "$p/build/check_fixtures.py"
node "$p/build/capture_playground.mjs"
python3 "$p/build/art.py"
python3 "$p/build/restore_metadata.py"
./target/release/vidni validate "$p"
cargo build --offline --manifest-path "$p/build/native/Cargo.toml" --target-dir target
for step in art propose dump align apply preview geometry media verify-long verify-short hear; do
    bash "$p/build/produce.sh" "$step" || exit 1
done
```

<details><summary>build/story.tsv</summary>

````text
# shelf	Two notes on a shelf
shelf	lamp=spare light bulb	Maya needs a spare light bulb for the hallway lamp. Above the tool drawer are three closed boxes and a card left by the person who packed them.
shelf	tag=box one has a red tag;;spare=box two holds a spare bulb	The first note says box one has a red tag. The second says box two holds a spare bulb.
shelf	rule=Every box with a red tag	The card also gives the household rule. Every box with a red tag holds a spare bulb. The family put those tags on to help people find a replacement.
forward	start=box one has the tag;;end=a second spare	Now box one has the tag named in the rule. The second note already points Maya to a spare in box two. Following the rule from box one’s tag points her to a second spare, in box one.
forward	givens=starting statements	These starting statements are the premises. Just as with the parcel shop's rule, a box that meets the condition gets the conclusion.
forward	tempt=box two has a red tag	It's tempting to add that box two has a red tag. After all, the second note already says there's a bulb inside. That step goes the other way.
# worlds	Two ways the shelf could be
worlds	ahead=World A;;bhead=World B	These two tables show ways the shelf could be arranged. World A is on the left. World B is on the right. Each describes all three boxes.
worlds	heads=red tag;;bulbs=spare bulb	Each row tells us whether that box has a red tag and whether it holds a spare bulb. True means yes. False means no.
worlds	one-tags=box one has a tag;;one-spares=box one holds a spare	In both tables, box one has a tag, as the first note says. In both, box one holds a spare, as the rule requires.
worlds	two-spares=box two contains a bulb	Both tables also say box two contains a bulb. They agree on every premise. For this shelf, a world means one complete way of filling in those cells.
universal	required=box one had its tag;;breach=empty	If box one had its tag but was empty, that shelf would break the household rule. We'd have to cross it off the list of possible worlds.
universal	every=every world that fits the premises	Box one holds a spare in every world that fits the premises. When a claim survives every way of keeping the premises true, we say the premises entail it. That's entailment.
# exception	One counterexample
compare	both=two different tag entries;;spares=bulb in both	The second box gets two different tag entries. There's a bulb in both versions of the shelf, exactly as the note says.
compare	yes=In world A;;no=In world B	In world A, box two has a red tag. In world B, someone tucked a bulb into a plain box. The household never promised to tag every spare.
compare	no=one counterexample	World B gives us one counterexample. Every premise holds there, and the claim that box two has a red tag fails. That settles whether the claim follows.
compare	yes=still possible	A tag on box two is still possible. World A shows that. To establish the tag from these premises, Maya would need it to appear in every allowed world.
# reasoner	What a proof promises
assurance	sound=called sound	A reasoner is a program that draws conclusions from premises. It's called sound when every conclusion it draws follows from them. From these notes and the household rule, a sound reasoner can derive the spare in box one. It never concludes that box two has a tag.
assurance	bound=one rule step	Our shelf claim needs one rule step. The tag record and the rule together support the spare in box one. No extra note about that spare was needed.
shelf-check	proof=proof of the claim	A true result gives Maya a proof of the claim under the assumptions in use. The person at the shelf still has a different job.
shelf-check	accuracy=right box;;fresh=last bulb	They can check whether the note names the right box and whether someone took the last bulb yesterday. A rule can be applied correctly to an old note.
shelf-check	missing=note went missing;;translation=same thing as the card	They can also check whether a note went missing, and whether the rule entered in the computer says the same thing as the card. Each of those checks needs evidence outside the proof.
# encoding	The shelf in Nibli
syntax	bin=Bin one;;set=red tag list	In the playground, we give each box a one-word name that starts with a capital letter, and we chose bins. Bin one is our box one. Putting it on the red tag list is how we'll record the first note.
syntax	pred=word member;;set=list it belongs to	The word member is the predicate name. It expresses the relationship between a box and the list it belongs to. The box comes first.
syntax	other=second note	The second note puts bin two on the list of boxes with spares. These lines record what Maya was given. A claim goes into a separate field for evaluation.
kb	cond=red tag list;;cons=spare list	The rule starts with a box on the red tag list and puts that same box on the spare list. The repeated variable keeps the box the same on both sides.
derived	claim=box one holds a spare;;badge=returns true	Maya evaluates the claim that box one holds a spare. It returns true. The playground shows where that answer came from.
derived	basis=red tag;;conclusion=spare	The explanation goes from the red tag to the spare. This is the same step that worked in every allowed version of the shelf.
# closed	The world the engine uses
smallest	facts=two written facts;;forced=Add the spare	Start with the two written facts. Add the spare that the rule forces for box one. Those are all the true entries we need for this example.
smallest	minimal=smallest world	The result is the smallest world that fits the shelf notes. Every true entry here is required. Any extra tag or bulb would be an addition.
missing	tag-result=returns false;;third-result=also false	The claim that box two has a tag returns false. The claim that box three holds a spare is also false in this run. The records support neither claim.
missing	other=world A	The playground is answering from that smallest world. Our world A can still have a tag on box two, even though the engine couldn't establish it from the notes.
absence	tilde=little wave;;badge=returns true	The little wave in front of a claim means not. This claim says that box two has no red tag. The playground returns true.
absence	closed=closed-world assumption	The explanation names the closed-world assumption. It's a policy for missing records: whatever the records don't establish counts as not so. No record gives box two a tag, so the claim that it has none comes back true.
absence	worlds=World A still fits	So this true answer doesn't follow from the notes alone. World A still fits the notes, and in World A box two has a tag.
absence	closed=closed-world assumption;;worlds=rules out World A	The answer also rests on the closed-world assumption. That assumption treats the records as complete, so it rules out World A: no record gives box two a tag. With the assumption added to the premises, only the smallest world is left, and there the claim holds.
# extra	One new note
changed	entry=one more note	Now Maya finds one more note. It says box two has a red tag. The second knowledge base contains the original rule and both earlier notes, plus this one.
changed	tag-after=tag claim is now true;;neg-after=negation is false	The tag claim is now true because the new note supplies it directly. The negation is false because the engine has the very evidence it was missing.
changed	one-after=spare in box one	The spare in box one still follows by the same rule. What changed was the record for box two. Maya never had to move a bulb to change the engine's answer.
# stamp	A date stamp in a library book
book	checked=checked out;;stamp=date stamp	A reading club has a similar rule. Every book that's checked out has a date stamp on the slip inside its cover. Maya opens a book and sees a stamp.
book	returned=returned yesterday;;old=older loan	The book could have been returned yesterday. The mark from an older loan would still be on the slip, and every book currently on loan could still have its stamp.
book	returned=returned book;;current=current loan record	That returned book is a counterexample to the claim that the stamp establishes a current loan. The club's current loan record could tell Maya who's borrowing the book today.
closing	tag=false;;spare=true	Back on the shelf, box two's tag reads false and its bulb reads true in this table. The original facts and the household rule all hold together here.
closing	why=one counterexample	That's why one counterexample settles it. The spare in box one follows from the premises. A tag on box two takes an extra piece of evidence. Next we'll look closely at rule direction, and why a one-way rule runs forward without running backward.
# short-story	
short-shelf	hall=hallway lamp;;notice=every box with a red tag	The hallway lamp needs a bulb. The household rule says every box with a red tag holds a spare bulb.
short-shelf	first=first box has a red tag;;second=second box holds a spare	A note says the first box has a red tag, so by the rule it holds a spare. Another note says the second box holds a spare. It's tempting to say the second box must have a red tag too.
short-world	tag=second box is plain;;bulb=a bulb inside;;first=first box has its tag	Here is one shelf that fits everything we know. The second box is plain, with a bulb inside. The first box has its tag and its bulb.
short-world	rule=Every tagged box	Every tagged box holds a spare, so the rule holds, and so do both notes. Yet the second box has no tag.
short-world	end=a counterexample	That one shelf is a counterexample. A red tag tells you there's a spare. A spare doesn't tell you there's a red tag. For the lamp, either box will do.
````

</details>

<details><summary>build/art.py</summary>

````text
"""QUINE illustrations and attributable crops from the bundled playground."""
import base64
import hashlib
import html
import json
from pathlib import Path

P = Path(__file__).resolve().parents[1]
CARDS = P/'build/cards'
CARDS.mkdir(exist_ok=True)
BG, PANEL, PANEL2, EDGE = '#0b0b10','#15151e','#1d1d28','#3a3a4a'
INK, MUTED, ACC = '#f4f3ef','#b1aebd','#f2542d'
DISPLAY, BODY, MONO = 'Space Grotesk','IBM Plex Sans','IBM Plex Mono'
scenes = {}
def esc(s):
    return html.escape(str(s),quote=True)
def txt(key,x,y,words,size=32,color=INK,font=BODY,anchor='start'):
    return f'<text id="{key}" x="{x}" y="{y}" font-family="{font}" font-weight="700" font-size="{size}" text-anchor="{anchor}" fill="{color}">{esc(words)}</text>'
def box(x,y,w,h,fill=PANEL,stroke=EDGE,r=12):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{fill}" stroke="{stroke}" stroke-width="2"/>'
def path(d,color=EDGE,width=3,fill='none'):
    return f'<path d="{d}" fill="{fill}" stroke="{color}" stroke-width="{width}" stroke-linejoin="round" stroke-linecap="round"/>'
def top(ch,title):
    return txt('series',64,66,'// '+ch,22,ACC,MONO)+txt('title',62,139,title,52,INK,DISPLAY)
def sub(key,x,y,words):
    return txt(key,x,y,words,23,MUTED,MONO)
def make(name,body,targets,wh=(1280,720)):
    width,height=wh
    svg=f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">'+box(0,0,width,height,BG,BG,0)+body+'</svg>\n'
    (CARDS/(name+'.svg')).write_text(svg)
    specs={}
    for key,v in targets.items():
        if isinstance(v,dict):
            specs[key]=v
        elif isinstance(v,list):
            specs[key]={'elements':v}
        else:
            specs[key]={'element':v}
        specs[key]['continuity']=name+'-'+key
    scenes[name]={'url':'build/cards/'+name+'.svg','targets':specs}
def code(key,x,y,chunks,size=32):
    result=f'<text id="{key}" x="{x}" y="{y}" font-family="{MONO}" font-size="{size}" font-weight="700" fill="{INK}" xml:space="preserve">'
    for ident,value in chunks:
        result+=f'<tspan id="{ident}">{esc(value)}</tspan>'
    return result+'</text>'
def union(boxes):
    x=min(b[0] for b in boxes); y=min(b[1] for b in boxes)
    return (x,y,max(b[0]+b[2] for b in boxes)-x,max(b[1]+b[3] for b in boxes)-y)

def excerpt(shot,identifier,focus,bindings,frame,pad=12):
    """The source is the entire original PNG. An SVG viewport frames measured DOM rows."""
    receipt_path='build/playground/'+shot+'.targets.json'
    receipt=json.loads((P/receipt_path).read_text())
    data=(P/receipt['image']).read_bytes()
    assert hashlib.sha256(data).hexdigest()==receipt['sha256']
    boxes=receipt['targets']; parts=[b for key in focus for b in boxes[key]]
    x,y,w,h=union(parts)
    x=max(0,x-pad); y=max(0,y-pad); w+=2*pad; h+=2*pad
    fx,fy,fw,fh=frame
    ratio=min(fw/w,fh/h); draw_w=w*ratio; draw_h=h*ratio
    image_id='image-'+identifier
    elem=f'<svg x="{fx}" y="{fy+(fh-draw_h)/2:.3f}" width="{draw_w:.3f}" height="{draw_h:.3f}" viewBox="{x} {y} {w} {h}" overflow="hidden"><image id="{image_id}" width="{receipt["width"]}" height="{receipt["height"]}" preserveAspectRatio="none" href="data:image/png;base64,{base64.b64encode(data).decode()}"/></svg>'
    targets={}
    for name,key in bindings.items():
        tx,ty,tw,th=union(boxes[key])
        assert tx>=x-.1 and ty>=y-.1 and tx+tw<=x+w+.1 and ty+th<=y+h+.1,(shot,key)
        targets[name]={'element':image_id,'capture':{'receipt':receipt_path,'target':key}}
    return elem,targets
def badge(shot,key,x,y,width=133,height=62):
    return excerpt(shot,key,['result-verdict'],{key:'result-verdict'},(x,y,width,height),pad=7)
def add_capture(body,targets,shot):
    drawing,extra=shot; targets.update(extra); return body+drawing

def keys(*names):
    return {name:name for name in names}

def shelf_crate(x,y,w,num):
    """Faces of three shut storage boxes; the card provides the tag information."""
    stripe='#797585'
    return (box(x+8,y+20,w-16,99,'#302e39','#666273',8)
            +box(x,y,w,29,'#43404d','#817d8d',7)
            +box(x+w/2-30,y+51,60,38,'#211f29',stripe,3)
            +txt('box-'+str(num),x+w/2,y+79,str(num),27,INK,MONO,'middle'))

def bulb(x,y,s=1):
    draw=path('M 32 4 C 11 4 2 19 4 35 C 5 47 19 55 20 67 H 44 C 45 55 59 47 60 35 C 62 18 53 4 32 4 Z','#ccc6b3',3,'#393630')
    draw+=path('M 25 62 V 45 L 18 34 L 28 40 L 34 32 L 39 40 L 46 34 L 39 46 V 62','#e7d8ad',2)
    draw+=path('M 21 69 H 43 M 21 75 H 43 M 25 81 H 39',MUTED,4)
    return f'<g transform="translate({x} {y}) scale({s})">{draw}</g>'

b=top('NEURO-SYMBOLIC LESSON 7','What the shelf notes prove')
b+=bulb(69,197,.85)+txt('lamp',146,248,'A spare light bulb',35,INK,DISPLAY)
for i,x in enumerate([72,239,406],1): b+=shelf_crate(x,336,140,i)
b+=path('M 184 365 Q 197 371 190 386',MUTED,2)+path('M 186 382 L 195 388 L 185 414 L 168 408 L 178 384 Z','#c36e5a',2,'#a84936')
b+='<circle cx="186" cy="389" r="2.2" fill="#211f29"/>'
b+=path('M 63 464 H 554 L 546 482 H 72 Z','#676373',2,'#494451')
b+=box(595,183,622,452,'#1b1a23')
b+=sub('card',629,237,'SHELF CARD')+path('M 629 260 H 1178')
b+=txt('tag',629,326,'Box 1 has a red tag.',36)+txt('spare',629,398,'Box 2 holds a spare bulb.',36)
b+=path('M 629 440 H 1178')+sub('policy',629,487,'HOUSEHOLD RULE')
b+=txt('rule',629,542,'Every box with a red tag',35,INK,DISPLAY)+txt('rule2',629,590,'holds a spare bulb.',35,INK,DISPLAY)
make('shelf',b,keys('lamp','tag','spare','rule'))

b=top('THE HOUSEHOLD RULE','From a tag to a bulb')
# All three starting statements: the narration calls them the premises and then
# leans on the second note.
b+=sub('prem',68,214,'STARTING STATEMENTS')+txt('given-tag',67,262,'Box 1 has a red tag.',33)
b+=txt('given-spare',67,310,'Box 2 holds a spare bulb.',33)+txt('given-rule',67,358,'Every red-tagged box holds a spare.',33)
b+=path('M 65 392 H 1215')+txt('condition',69,470,'Box 1 has the tag',43,INK,DISPLAY)
b+=path('M 526 456 H 660 M 639 439 L 660 456 L 639 473',MUTED,4)+txt('end',710,470,'Box 1 holds a spare',42,INK,DISPLAY)
b+=sub('maybe',68,574,'PROPOSED SECOND CLAIM')+txt('tempt',68,635,'Box 2 has a red tag.',36)
make('forward',b,{'start':'condition','end':'end','tempt':'tempt','givens':['given-tag','given-spare','given-rule']})

models=json.loads((P/'build/fixtures/worlds.json').read_text())['examples']
def world_panel(prefix,world,x,y,w=548):
    """One written verdict in every table cell, with a separate measured SVG element."""
    t=lambda name,cx,cy,s,size,font=BODY,color=INK: txt(prefix+name,cx,cy,s,size,color,font)
    h=365
    a=box(x,y,w,h)
    a+=t('title',x+26,y+56,'World '+world,39,DISPLAY)
    for i,title in enumerate(['Box','Red tag','Spare bulb']):
        a+=t('h'+str(i),x+[30,158,340][i],y+115,title,27,BODY,MUTED)
    a+=path(f'M {x+24} {y+134} H {x+w-24}')
    for k,row in enumerate(models[world],1):
        cy=y+183+(k-1)*69
        a+=t('n'+str(k),x+35,cy,str(k),32,MONO)
        for c,val in enumerate(row):
            a+=t(('t' if c==0 else 's')+str(k),x+[158,340][c],cy,str(val).upper(),30,MONO)
        if k<3:a+=path(f'M {x+24} {cy+20} H {x+w-24}',EDGE,2)
    return a

def two_worlds(title,footer):
    return (top('POSSIBLE SHELVES',title)+world_panel('a','A',64,200)+world_panel('b','B',663,200)
            +txt('footer',65,649,footer,31,MUTED))
targets={'ahead':'atitle','bhead':'btitle','heads':['ah1','bh1'],'bulbs':['ah2','bh2'],
         'one-tags':['at1','bt1'],'one-spares':['as1','bs1'],'two-spares':['as2','bs2']}
make('worlds',two_worlds('Two ways the shelf could be','Each table respects both notes and the household rule.'),targets)
make('compare',two_worlds('The claim about box 2','Claim under review   ·   Box 2 has a red tag.'),{'both':['at2','bt2'],'spares':['as2','bs2'],'yes':'at2','no':'bt2'})

b=top('ENTAILMENT','What box 1 must contain')
b+=box(66,200,1147,213)+sub('invalid',101,253,'A SHELF THAT BREAKS THE RULE')
b+=txt('required',101,342,'Box 1 has a red tag',39,INK,DISPLAY)+txt('join',564,340,'and',32,MUTED)
b+=txt('breach',682,342,'Box 1 is empty',42,INK,DISPLAY)
b+=txt('claim',67,505,'Box 1 holds a spare',47,INK,DISPLAY)
b+=txt('every',67,595,'True in every world that fits the premises',36)
make('universal',b,keys('required','breach','every'))

b=top('REASONING FROM PREMISES','What supports this conclusion')
b+=box(65,205,1146,230)+txt('sound',95,278,'Soundness',42,INK,DISPLAY)
b+=txt('sound-a',95,351,'Each conclusion follows from the premises.',32)
b+=txt('bound',68,545,'Box 1: the tag and one rule step establish a spare.',32,MUTED)
make('assurance',b,keys('sound','bound'))

b=top('CHECKING THE PREMISES','The person at the shelf')
b+=box(66,195,1146,101)+txt('proof',98,260,'A proof from the encoded notes and assumptions',36,INK,DISPLAY)
for i,(key,head,detail) in enumerate([('accuracy','Accuracy','The right box'),('fresh','Date','The last bulb is still there'),('missing','Coverage','Every relevant note'),('translation','Wording','The rule means what the card says')]):
    y=377+i*80;b+=txt('label-'+key,70,y,head,29,MUTED,MONO)+txt(key,356,y,detail,33)+path(f'M 65 {y+18} H 1212',EDGE,2)
make('shelf-check',b,keys('proof','accuracy','fresh','missing','translation'))

def embed(b,t,shot,name,terms,bindings,frame,pad=12):
    return add_capture(b,t,excerpt(shot,name,terms,bindings,frame,pad))
f1='kb-text/member(Bin1, RedTagBins)./1';f2='kb-text/member(Bin2, SpareBins)./1'
b=top('SHELF RECORDS','A box and the list it belongs to');t={}
b+=sub('first',68,226,'FIRST NOTE')+box(64,246,1150,115)
b=embed(b,t,'derived','first',[f1],{'bin':'kb-text/Bin1/1','pred':'kb-text/member/3','set':'kb-text/RedTagBins/2'},(94,254,1000,100),18)
b+=sub('second',68,438,'SECOND NOTE')+box(64,458,1150,112)
b=embed(b,t,'derived','second',[f2],{'other':f2},(94,467,1000,93),17)
b+=txt('names',66,649,'Bin1 and Bin2 are the names used for boxes 1 and 2.',31,MUTED)
make('syntax',b,t)

rulekey='kb-text/all $b: member($b, RedTagBins) -> member($b, SpareBins)./1'
b=top('PLAYGROUND  /  KNOWLEDGE BASE','The same box on both lists');t={}
b+=sub('items',68,224,'ONE RULE AND TWO SHELF NOTES')+box(64,246,1150,257)
b=embed(b,t,'derived','kb',[rulekey,f1,f2],{'cond':'kb-text/RedTagBins/1','cons':'kb-text/SpareBins/1'},(91,264,1098,213),17)
b+=txt('gloss',67,615,'If a box has a red tag, that box holds a spare bulb.',35,INK,DISPLAY)
make('kb',b,t)

b=top('PLAYGROUND  /  CLAIM','Box 1 holds a spare');t={}
b+=sub('ch',67,228,'CLAIM')+sub('v',948,228,'VERDICT')
k='claim-text/member(Bin1, SpareBins)./1'
b=embed(b,t,'derived','query',[k],{'claim':k},(64,255,812,110),18)
b=add_capture(b,t,badge('derived','badge',945,268,167,80))
b+=path('M 64 402 H 1214')+sub('proof',67,479,'FROM THE PLAYGROUND EXPLANATION')
b=embed(b,t,'derived','proof',['why-ink'],{'basis':'why/RedTagBins/1','conclusion':'why/SpareBins/1'},(65,508,1150,116),18)
make('derived',b,t)

b=top('NIBLI’S CLOSED-WORLD READING','Building the smallest world')
b+=world_panel('b','B',65,199)
b+=sub('source',650,243,'THE TWO WRITTEN FACTS')
b+=txt('g1',650,302,'Box 1 has a red tag.',32)+txt('g2',650,352,'Box 2 holds a spare.',32)
b+=sub('rel',650,441,'ADDED BY THE RULE')+txt('forced',650,500,'Box 1 holds a spare.',32)
b+=txt('minimal',66,644,'Smallest world · only the required cells are true.',32,INK,DISPLAY)
make('smallest',b,{'facts':['g1','g2'],'forced':'bs1','minimal':'minimal'})

b=top('PLAYGROUND  /  TWO CLAIMS','What the records establish');t={}
for i,(shot,description,target) in enumerate([('tag-missing','Box 2 has a red tag.','tag-result'),('third','Box 3 holds a spare bulb.','third-result')]):
    y=200+i*147;b+=box(65,y,1149,125)+txt('claim'+str(i),98,y+79,description,39,INK,DISPLAY)
    b=add_capture(b,t,badge(shot,target,940,y+26,163,73))
b+=txt('other',66,609,'World A allows a tag on box 2.',36,MUTED)
t['other']='other';make('missing',b,t)

b=top('PLAYGROUND  /  NEGATION','A claim about the missing tag');t={}
b+=sub('ch',67,211,'CLAIM')+sub('v',948,211,'VERDICT')
k='claim-text/member(Bin2, RedTagBins)./1'
b=embed(b,t,'absent','claim',[k,'claim-text/~/1'],{'tilde':'claim-text/~/1'},(65,241,846,98),16)
b=add_capture(b,t,badge('absent','badge',946,252,160,73))
b+=sub('why',67,415,'FROM THE PLAYGROUND EXPLANATION')
b=embed(b,t,'absent','closed',['why/closed-world assumption/1','why/nothing known contradicts it/1'],{'closed':'why/closed-world assumption/1'},(65,432,1148,125),14)
b+=txt('worlds',68,642,'World A still allows the tag.',34,MUTED)
t['worlds']='worlds';make('absence',b,t)

b=top('SECOND KNOWLEDGE BASE','One more note about box 2');t={}
k='kb-text/member(Bin2, RedTagBins)./1'
b+=sub('add',68,211,'ONE NEW PREMISE IN THE PLAYGROUND')
b=embed(b,t,'given','added',[k],{'entry':k},(66,226,870,86),14)
for i,(shot,desc,key) in enumerate([('given','Box 2 has a red tag.','tag-after'),('no-longer-absent','Box 2 has no red tag.','neg-after'),('still-derived','Box 1 holds a spare.','one-after')]):
    y=350+i*103;b+=path(f'M 65 {y-18} H 1214',EDGE,2)+txt('claim'+str(i),68,y+44,desc,37,INK,DISPLAY)
    b=add_capture(b,t,badge(shot,key,935,y-1,156,70))
make('changed',b,t)

b=top('A READING CLUB','The stamp in the book')
# A loan slip with the book's earlier stamp laid next to the present loan record.
b+=box(66,198,485,368,'#282530','#615b69')+box(84,185,483,370,'#1d1b23','#726c7a')
b+=sub('slip',117,249,'LOAN SLIP')+path('M 115 273 H 535')
b+=txt('stamp',115,347,'Date stamp',42,INK,DISPLAY)+txt('old',116,414,'12 MAY',48,'#daab94',MONO)+path('M 116 433 H 348','#9c786a',2)
b+=txt('returned',617,353,'Returned yesterday',36,INK,DISPLAY)+txt('current',616,478,'Current loan record',36,INK,DISPLAY)
b+=sub('poss',617,295,'ONE POSSIBLE HISTORY')+sub('now',617,426,'EVIDENCE NEEDED TODAY')
b+=txt('checked',66,642,'Club rule · Every checked-out book has a date stamp.',32,MUTED)
make('book',b,keys('checked','stamp','old','returned','current'))

b=top('COUNTEREXAMPLE','The original shelf notes')
b+=world_panel('b','B',65,198)
b+=sub('original',649,257,'ORIGINAL PREMISES')+txt('holds',648,315,'Both notes hold.',36)+txt('rule',648,369,'The household rule holds.',34)
b+=sub('claim',649,446,'CLAIM ABOUT BOX 2')+txt('fails',648,504,'“Has a red tag” is false.',35,INK,DISPLAY)
b+=txt('why',66,649,'One counterexample is enough.',39,INK,DISPLAY)
make('closing',b,{'tag':'bt2','spare':'bs2','why':'why'})

# The YouTube safe area gives the Short a wide illustration band between its
# title and captions. Use the full width of that band for the notes and cells.
def short_title(title):
    return txt('title',25,64,title,52,INK,DISPLAY)

b=short_title('The box without a red tag')
b+=bulb(28,88,.55)+txt('hall',82,127,'A bulb for the hallway lamp',39,INK,DISPLAY)
b+=box(23,151,754,168)+sub('ch',48,190,'HOUSEHOLD RULE')
b+=txt('notice',47,247,'Every box with a red tag',44,INK,DISPLAY)+txt('policy',47,300,'holds a spare bulb.',44,INK,DISPLAY)
b+=sub('n',27,370,'SHELF NOTES')+txt('first',27,435,'Box 1 has a red tag.',46)+txt('second',27,511,'Box 2 holds a spare.',46)
make('short-shelf',b,keys('hall','notice','first','second'),(800,547))

b=short_title('One possible shelf')
b+=txt('rule',26,131,'Every tagged box holds a spare.',40)
b+=box(23,159,754,301)
short_columns=[54,253,514]
for i,heading in enumerate(['Box','Red tag','Spare bulb']):
    b+=txt('head'+str(i),short_columns[i],212,heading,36,MUTED,DISPLAY)
b+=path('M 48 231 H 750')
for row,(tag,spare) in enumerate(models['B'],1):
    y=290+70*(row-1)
    for x,k,word in zip(short_columns,['n','t','s'],[str(row),str(tag).upper(),str(spare).upper()]):
        b+=txt('b'+k+str(row),x,y,word,42,INK,MONO)
    if row<3:b+=path(f'M 48 {y+19} H 750',EDGE,2)
b+=txt('end',26,528,'One counterexample.',48,INK,DISPLAY)
make('short-world',b,{'tag':'bt2','bulb':'bs2','first':['bt1','bs1'],'third':['bt3','bs3'],'rule':'rule','end':'end'},(800,547))

# The same shelf fact moves from the second note to row two, spare-bulb column.
# Carry its reading time onto that cell when the Short reveals the table.
for scene,target in [('short-shelf','second'),('short-world','bulb')]:
    scenes[scene]['targets'][target]['continuity']='short-box-two-spare'
````

</details>

<details><summary>build/restore_metadata.py</summary>

````text
"""Rebuild derived writing and originality inputs from the editable Vidni script."""
from pathlib import Path
import json,tomllib

project=Path(__file__).resolve().parents[1]
config=tomllib.loads((project/'vidni.toml').read_text())
lines=config['lines']
stats={}
for cut in config['cuts']:
    included=[line for line in lines if cut['id'] in line.get('only',[cut['id']])]
    stats[cut['id']]=dict(lines=len(included),words=sum(len(l['show'].split()) for l in included),
                          cues=sum(len(l.get('emphasis',[])) for l in included))
out=project/'build'
(out/'writing.json').write_text(json.dumps(dict(cuts=stats,storyboard=lines),indent=2)+'\n')
body='\n\n'.join(line['show'] for line in lines)
(out/'narration-originality.md').write_text('<!-- VIEWER_BRIEFS_START -->\n### L01 — What the Shelf Notes Prove\n\n'+body+'\n\n<!-- VIEWER_BRIEFS_END -->\n')
````

</details>

<details><summary>build/capture_playground.mjs</summary>

````text
// Capture the real bundled Dioxus/WASM playground. No engine or result mocks.
import assert from 'node:assert/strict';
import {chromium} from '../../../../nibli-learn/node_modules/playwright/index.mjs';
import {createServer} from 'node:http';
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {dirname,extname,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';
const project=dirname(dirname(fileURLToPath(import.meta.url)));
const site=resolve(project,'../../../dhilipsiva.dev/public');
const out=project+'/build/playground';await mkdir(out,{recursive:true});
const manifest=JSON.parse(await readFile(site+'/nibli-playground/build-manifest.json','utf8'));
const wasm=await readFile(site+'/nibli-playground/assets/nibli-ui_bg-dxha398699a91accdef.wasm');
const playgroundWasmSha256=createHash('sha256').update(wasm).digest('hex');
// The site build script's shared manifest hashes the separate guided-page module.
const guidedWasm=await readFile(site+'/nibli/wasm/nibli_wasm_bg.wasm');
assert.equal(createHash('sha256').update(guidedWasm).digest('hex'),manifest.wasm_sha256);
const mime={'.html':'text/html','.js':'text/javascript','.wasm':'application/wasm','.css':'text/css','.json':'application/json'};
const server=createServer(async(req,res)=>{try{let name=decodeURIComponent(new URL(req.url,'http://localhost').pathname);if(name.endsWith('/'))name+='index.html';const file=resolve(site,'.'+name);if(!file.startsWith(site+'/'))throw Error('path');const bytes=await readFile(file);res.writeHead(200,{'content-type':mime[extname(file)]||'application/octet-stream'}).end(bytes);}catch{res.writeHead(404).end();}});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
const browser=await chromium.launch({executablePath:'/nix/store/fqriy9vihl23l4md56qgiks8z0d2xdlw-chromium-156.0.8078.79/bin/chromium',headless:true});
const url=`http://127.0.0.1:${server.address().port}/nibli-playground/`;
const rule='all $b: member($b, RedTagBins) -> member($b, SpareBins).';
const red1='member(Bin1, RedTagBins).', spare2='member(Bin2, SpareBins).', spare1='member(Bin1, SpareBins).', red2='member(Bin2, RedTagBins).', spare3='member(Bin3, SpareBins).';
const base=[rule,red1,spare2].join('\n');
assert.ok(process.env.FONTCONFIG_FILE,'Run in the pinned Vidni Nix shell');
const fontconfigSha256=createHash('sha256').update(await readFile(process.env.FONTCONFIG_FILE)).digest('hex');
const blockedOrigins=new Set();
const checks=[];const captures=[];const pageErrors=[];let page;
const kr=async()=>{await page.locator('button.tab').filter({hasText:/nibli kr/i}).first().click();};
const back=async()=>{await page.locator('button.tab').filter({hasText:/back-translation/i}).first().click();};
async function fresh(kb,claim=spare1){
 if(page)await page.close();
 page=await browser.newPage({viewport:{width:1280,height:720},deviceScaleFactor:3,reducedMotion:'reduce'});page.setDefaultTimeout(10000);page.on('pageerror',e=>pageErrors.push(String(e)));
 await page.route('**/*',async route=>{const origin=new URL(route.request().url()).origin;if(origin===new URL(url).origin)await route.continue();else{blockedOrigins.add(origin);await route.abort();}});
 await page.goto(url,{waitUntil:'domcontentloaded'});await page.locator('#query-input').waitFor();await page.waitForFunction(()=>{const e=document.querySelector('.main-row .col-tabs');return e&&getComputedStyle(e).borderTopLeftRadius!=='0px'&&[...document.querySelectorAll('link[rel=stylesheet]')].length>=2&&[...document.querySelectorAll('link[rel=stylesheet]')].every(l=>l.sheet);});await page.evaluate(()=>document.fonts.ready);await page.locator('.source-input').fill('');await kr();await page.locator('#kb-kr-editor').fill(kb);await page.locator('#query-input').fill(claim);
}
async function approve(){await back();await page.getByRole('button',{name:'Use reviewed encoding',exact:true}).click();}
async function query(q,want){let previous=await page.locator('#output-log .output-entry').count();if(await page.locator('#query-input').inputValue()!==q){await page.locator('#query-input').fill(q);await page.waitForFunction(()=>document.querySelectorAll('#output-log .output-entry').length===0);previous=0;}await page.locator('#query-input').press('Enter');await page.waitForFunction(n=>document.querySelectorAll('#output-log .output-entry').length===n,previous+1);const row=page.locator('#output-log .output-entry').last();await row.waitFor();assert.equal((await row.locator('.output-result').innerText()).trim(),want);assert.equal((await row.locator('.output-input').innerText()).trim(),q);return await row.innerText();}
async function shot(name){
 await page.mouse.move(0,0);
 await page.evaluate(()=>document.activeElement?.blur());
 await page.evaluate(async()=>{await document.fonts.ready;await Promise.all(document.getAnimations().map(a=>a.finished.catch(()=>{}))); await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});
 const regions={workspace:'.app-shell',header:'.app-header',custom:'.app-header__examples',kb:'.main-row .col-tabs', 'kb-tabs':'.main-row .tab-bar','kb-code':'#kb-kr-highlight',claim:'.query-row .col-tabs','claim-tabs':'.query-row .tab-bar','claim-field':'.query-bar','claim-code':'#query-input-hl',proof:'.main-row .col-proof','proof-content':'.proof-tree-container',log:'.output-log-container',history:'#output-log',result:'#output-log .output-entry:last-child',profile:'.output-profile',review:'.back-translation',status:'.kb-status-bar'};
 const scopes={'kb-text':'#kb-kr-highlight','claim-text':'#query-input-hl',result:'#output-log .output-entry:last-child',history:'#output-log','proof-line':'.proof-tree > .proof-node > .proof-row > .proof-label','proof-verdict':'.proof-tree > .proof-node > .proof-row','proof-all':'.proof-tree','why':'.proof-why-text','review-text':'.back-translation',status:'.kb-status-bar',error:'.translate-error'};
 const terms=[rule,red1,spare2,spare1,red2,spare3,'Bin1','Bin2','Bin3','member','RedTagBins','SpareBins','$b','->','~','TRUE','FALSE','Bin1 is a member of RedTagBins','Bin1 is a member of SpareBins','closed-world assumption','nothing known contradicts it','Nothing known establishes','No witness found','is a member','[given]','Use reviewed encoding'];
 const measured=await page.evaluate(({regions,scopes,terms})=>{
  const targets={},contents={};
  const rect=r=>[r.x*3,r.y*3,r.width*3,r.height*3];
  const visible=e=>!!e&&getComputedStyle(e).visibility!=='hidden'&&e.getBoundingClientRect().width>0&&e.getBoundingClientRect().height>0;
  const first=selector=>[...document.querySelectorAll(selector)].find(visible);
  for(const [key,selector] of Object.entries(regions)){const e=first(selector);if(e)targets[key]=[rect(e.getBoundingClientRect())];}
  const action=[...document.querySelectorAll('button')].find(e=>visible(e)&&e.textContent.trim()==='Use reviewed encoding');
  if(action)targets['review-action']=[rect(action.getBoundingClientRect())];
  const error=first('.main-row .translate-error')||first('.query-row .translate-error');
  if(error)targets.error=[rect(error.getBoundingClientRect())];
  for(const [scope,selector] of Object.entries(scopes)){
   const root=scope==='error'?error:first(selector);if(!root)continue;
   const nodes=[];let text='';const walker=document.createTreeWalker(root,NodeFilter.SHOW_TEXT);
   while(walker.nextNode()){nodes.push([walker.currentNode,text.length]);text+=walker.currentNode.textContent;}
   contents[scope]=text;
   const ink=[];for(const [node] of nodes){if(!node.textContent.trim())continue;const r=document.createRange();r.selectNodeContents(node);ink.push(...[...r.getClientRects()].filter(b=>b.width>0&&b.height>0).map(rect));}if(ink.length)targets[scope+'-ink']=ink;
   for(const term of terms){let count=0;for(let at=0;(at=text.toLowerCase().indexOf(term.toLowerCase(),at))>=0;at+=term.length){
    const boxes=[];for(const [node,start] of nodes){const lo=Math.max(0,at-start),hi=Math.min(node.length,at+term.length-start);if(lo>=hi)continue;const range=document.createRange();range.setStart(node,lo);range.setEnd(node,hi);boxes.push(...[...range.getClientRects()].filter(r=>r.width>0&&r.height>0).map(rect));}
    if(boxes.length)targets[scope+'/'+term+'/'+(++count)]=boxes;
   }}
  }

  const verdict=first('#output-log .output-entry:last-child .output-result');if(verdict)targets['result-verdict']=[rect(verdict.getBoundingClientRect())];
  // Syntax colouring splits one selected phrase into adjacent DOM text nodes.
  // Join only touching fragments on the same measured baseline; keep separate
  // rows and genuine gaps separate. Preserve raw measurements as evidence.
  const rawTargets=structuredClone(targets);
  for(const [key,boxes] of Object.entries(targets)){
   const joined=[];
   for(const b of [...boxes].sort((a,b)=>Math.abs(a[1]-b[1])<=1.5?a[0]-b[0]:a[1]-b[1])){
    const a=joined.at(-1);
    if(a&&Math.abs(a[1]-b[1])<=1.5&&Math.abs(a[3]-b[3])<=3&&b[0]<=a[0]+a[2]+3){
     const right=Math.max(a[0]+a[2],b[0]+b[2]),bottom=Math.max(a[1]+a[3],b[1]+b[3]);
     a[0]=Math.min(a[0],b[0]);a[1]=Math.min(a[1],b[1]);a[2]=right-a[0];a[3]=bottom-a[1];
    }else joined.push([...b]);
   }
   targets[key]=joined;
  }
  return {targets,rawTargets,contents};
 },{regions,scopes,terms});
 const file=name+'.png';await page.screenshot({path:out+'/'+file});
 const bytes=await readFile(out+'/'+file);const text=await page.locator('body').innerText();
 await writeFile(out+'/'+name+'.txt',text);
 const receipt={schema:1,image:'build/playground/'+file,sha256:createHash('sha256').update(bytes).digest('hex'),width:3840,height:2160,browser:await browser.version(),targets:measured.targets};
 await writeFile(out+'/'+name+'.raw-targets.json',JSON.stringify({image:receipt.image,sha256:receipt.sha256,raw_targets:measured.rawTargets,measurement:'DOM Ranges at 3x; adjacent same-baseline fragments joined in the native receipt'},null,2)+'\n');
 await writeFile(out+'/'+name+'.targets.json',JSON.stringify(receipt,null,2)+'\n');
 captures.push({name,text,file,contents:measured.contents,receipt:name+'.targets.json'});console.log('captured',name,Object.keys(measured.targets).length,'measured targets');
}

async function reviewed(kb,claim){await fresh(kb,claim);await approve();await kr();}
async function verdict(name,claim,want){
 await query(claim,want);
 await shot(name);checks.push(name+' — '+want);
}
try{
 await fresh(base,spare1);await back();
 assert.match(await page.locator('.back-translation').innerText(),/redtagbins/i);
 await shot('readback');await approve();await kr();
 await verdict('derived',spare1,'TRUE');
 assert.match(await page.locator('.proof-why-text').innerText(),/RedTagBins/i);
 await verdict('tag-missing',red2,'FALSE');await verdict('third',spare3,'FALSE');
 await verdict('absent','~'+red2,'TRUE');assert.match(await page.locator('.proof-why-text').innerText(),/closed-world assumption/i);
 await reviewed(base+'\n'+red2,spare1);
 await verdict('still-derived',spare1,'TRUE');await verdict('given',red2,'TRUE');
 await verdict('no-longer-absent','~'+red2,'FALSE');
 assert.deepEqual(pageErrors,[]);
 const receipt={date:'2026-11-23',surface:'Bundled Dioxus playground on loopback',manifest,playgroundWasmSha256,fontconfigSha256,blockedRemoteOrigins:[...blockedOrigins],viewport:[1280,720],scale:3,browser:await browser.version(),checks,pageErrors,captures,allPassed:true};
 await writeFile(out+'/receipt.json',JSON.stringify(receipt,null,2)+'\n');console.log('PASS',checks.length,'evaluations;',captures.length,'captures');
}catch(e){if(page){await page.screenshot({path:out+'/failure.png'});await writeFile(out+'/failure.txt',await page.locator('body').innerText());}throw e;}
finally{await browser.close();await new Promise(r=>server.close(r));}
````

</details>

<details><summary>build/check_fixtures.py</summary>

````text
"""Replay the existing shelf expectations and enumerate the possible shelves."""
import hashlib
import importlib.util
import itertools
import json
import os
from pathlib import Path
import subprocess

project = Path(__file__).resolve().parents[1]
engine = project.parents[2] / 'nibli'
course = engine / 'book/editorial/youtube-course'
fixtures = course / 'fixtures/L01'
out = project / 'build/fixtures'
spec = importlib.util.spec_from_file_location('course_runner', course/'tools/run_fixtures.py')
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
runtime = json.loads((course/'fixtures/V03a/parcel-results.json').read_text())
sha = lambda f: hashlib.sha256(f.read_bytes()).hexdigest()
manifest = {name: {'input': sha(fixtures/(name+'.nibli')), 'expected': sha(fixtures/(name+'.expect.json'))}
            for name in ['smallest-world','one-more-fact']}
(out/'input-manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
rows = []
for name in manifest:
    source = fixtures / (name + '.nibli')
    expectations = json.loads(source.with_suffix('.expect.json').read_text())
    inputs = [line for line in source.read_text().splitlines() if line and not line.startswith('#')]
    for profile in ['off','on']:
        env = {k:v for k,v in os.environ.items() if not k.startswith('NIBLI_')}
        env.update(NIBLI_QUIET='1',NIBLI_WASM_PATH=str(engine/'target/wasm32-wasip2/debug/nibli.wasm'),NIBLI_MATERIALIZE=str(int(profile=='on')),NIBLI_MAX_CHAIN_DEPTH='10',NIBLI_EXISTENTIAL_IMPORT='0')
        proc = subprocess.run([runtime['loader'],'--library-path',runtime['library_path'],str(engine/'target/debug/nibli-host')],cwd=engine,env=env,input='\n'.join(inputs+[':quit','']),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180,check=True)
        start = proc.stdout.index('nibli> ')
        transcript = proc.stdout[start:]
        dest = out/(name+'.'+profile+'.txt')
        dest.write_text(transcript)
        errors = runner.check(expectations, runner.blocks(transcript,'nibli> '), profile)
        assert not errors, errors
        rows.append(dict(session=name,profile=profile,claims=len(expectations['expect']),transcript=dest.name,sha256=sha(dest),matches_archived_capture=(fixtures/dest.name).read_bytes()==dest.read_bytes()))
# Each pair in a world is (red tag, spare bulb). Enumerate all assignments independently.
worlds=[]
for bits in itertools.product([False,True],repeat=6):
    world=list(zip(bits[::2],bits[1::2]))
    if world[0][0] and world[1][1] and all(not tag or spare for tag,spare in world):
        worlds.append(world)
assert len(worlds)==6 and all(w[0][1] for w in worlds)
assert sum(w[1][0] for w in worlds)==3
a=[(True,True),(True,True),(False,False)]
b=[(True,True),(False,True),(False,False)]
assert a in worlds and b in worlds
assert all(all(not bit or comp for row,other in zip(b,w) for bit,comp in zip(row,other)) for w in worlds)
(out/'worlds.json').write_text(json.dumps({'examples':{'A':a,'B':b},'assignments':64,'consistent':worlds},indent=2)+'\n')
report=dict(date='2026-11-23',inputs=manifest,engine=runner.engine_identity(engine),runs=rows,expectations=sum(r['claims'] for r in rows),allowed_worlds=len(worlds))
(out/'results.json').write_text(json.dumps(report,indent=2)+'\n')
print(report['expectations'],'host expectations passed;',len(worlds),'of 64 assignments fit the shelf.')
````

</details>

<details><summary>build/align_dtw.py</summary>

````text
import concurrent.futures,hashlib,json,os,subprocess
from pathlib import Path
P=Path(__file__).resolve().parents[1]
MODEL_SHA='a03779c86df3323075f5e796cb2ce5029f00ec8869eee3fdfb897afe36c6d002'
assert hashlib.sha256(Path(os.environ['VIDNI_WHISPER_MODEL']).read_bytes()).hexdigest()==MODEL_SHA
# L01_VOICE=takes aligns the recorded narration; the default is the draft voice.
TAKES=os.environ.get('L01_VOICE')=='takes'
REVIEW=P/('build/review/recorded-voice' if TAKES else 'build/review')
out=(REVIEW/'dtw') if TAKES else P/'build/cues/dtw-aligned';out.mkdir(parents=True,exist_ok=True)
items={}
for cut in ['long','short']:
    for c in json.loads((REVIEW/f'{cut}-cues.json').read_text()):items[c['binding']['audio']]=c
def run(item):
    sha,c=item;dest=out/sha
    assert hashlib.sha256(Path(c['audio']).read_bytes()).hexdigest()==sha
    if not dest.with_suffix('.json').exists():
        cmd=[os.environ.get('VIDNI_WHISPER','whisper-cli'),'-m',os.environ['VIDNI_WHISPER_MODEL'],'-f',c['audio'],'-ojf','-sow','-ml','1','-ng','-nfa','-t','4','-dtw','base.en','-of',str(dest)]
        r=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=180)
        dest.with_suffix('.log').write_text(r.stdout)
        if r.returncode:raise RuntimeError(c['line_id']+': '+r.stdout[-1000:])
    d=json.loads(dest.with_suffix('.json').read_text())
    tokens=[t for s in d['transcription'] for t in s.get('tokens',[]) if t.get('t_dtw',-1)>=0]
    assert tokens,c['line_id']
    return {'line':c['line_id'],'audio':sha,'wav':c['audio'],'receipt':str(dest.with_suffix('.json').relative_to(P)),'tokens':len(tokens),'model_sha256':MODEL_SHA,'method':'whisper token DTW base.en, flash attention disabled, lexical-token centres'}
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
    result=[]
    for row in pool.map(run,items.items()):result.append(row);print(row['line'],row['tokens'],flush=True)
(out/'index.json').write_text(json.dumps(result,indent=2)+'\n')
print('Aligned',len(result),'exact audio clips with the pinned local DTW model.')
````

</details>

<details><summary>build/prepare_timings.py</summary>

````text
"""Advisory phrase intervals from the exact synthetic audio's pinned DTW tokens.
Never verifies cues. Explicit recognition substitutions are evidence, not script edits.
"""
import json,os,re
from pathlib import Path
P=Path(__file__).resolve().parents[1]
# L01_VOICE=takes prepares timings for the recorded narration; the default is the draft voice.
TAKES=os.environ.get('L01_VOICE')=='takes'
REVIEW=P/('build/review/recorded-voice' if TAKES else 'build/review')
DTW=(REVIEW/'dtw') if TAKES else P/'build/cues/dtw-aligned'
clean=lambda s:re.sub(r'[^a-z0-9]','',s.lower())
choices = REVIEW/'recognition-substitutions.json'
TAKES_SUBSTITUTIONS = json.loads(choices.read_text()) if TAKES and choices.exists() else {}
def silences(path,min_gap=0.2):
    """Measured quiet stretches of a take: 10 ms RMS windows below 6% of its 95th-percentile level."""
    import array,math,wave
    with wave.open(path) as h:
        assert h.getnchannels()==1 and h.getsampwidth()==2
        rate=h.getframerate();a=array.array('h');a.frombytes(h.readframes(h.getnframes()))
    win=rate//100;env=[math.sqrt(sum(x*x for x in a[i:i+win])/win) for i in range(0,len(a)-win,win)]
    level=sorted(env)[int(len(env)*.95)];quiet=level*.06;out=[];begin=None
    for i,e in enumerate(env+[level]):
        if e<quiet and begin is None:begin=i
        if e>=quiet and begin is not None:
            if (i-begin)/100>=min_gap:out.append((begin/100,i/100))
            begin=None
    return out
substitutions=json.loads(choices.read_text()) if choices.exists() else {}
# Recognition of the recorded voice differs from the draft voice, so it has its own table.
if TAKES:substitutions=TAKES_SUBSTITUTIONS
edges_file=REVIEW/'acoustic-edges.json'
acoustic_edges=json.loads(edges_file.read_text()) if edges_file.exists() else {}
result={};unresolved=[];comparisons=[]
for cut in ['long','short']:
 for c in json.loads((REVIEW/f'{cut}-cues.json').read_text()):
  path=DTW/f"{c['binding']['audio']}.json"
  data=json.loads(path.read_text())
  tokens=[{'text':t['text'],'norm':clean(t['text']),'at':t['t_dtw']/100} for s in data['transcription'] for t in s['tokens'] if t.get('t_dtw',-1)>=0 and t['id']<50257 and clean(t['text'])]
  def find(phrase):
   wanted=clean(phrase);matches=[]
   for i in range(len(tokens)):
    text=''
    for j in range(i,len(tokens)):
     text+=tokens[j]['norm']
     if text==wanted:matches.append((i,j));break
     if not wanted.startswith(text):break
   return matches
  heard=c['phrase'];matches=find(heard);occ=c.get('occurrence') or 1;basis='Exact phrase in pinned DTW recognition.'
  if len(matches)!=1 and c['key'] in substitutions:
   heard,occ,basis=substitutions[c['key']];matches=find(heard)
  if not matches or (len(matches)!=1 and c['key'] not in substitutions and c.get('occurrence') is None) or len(matches)<occ:
   unresolved.append({'key':c['key'],'phrase':c['phrase'],'tried':heard,'text':''.join(t['text'] for t in tokens),'matches':matches});continue
  i,j=matches[occ-1]
  first,last=tokens[i]['at'],tokens[j]['at']
  # A line's opening phrase starts with the line: a DTW token time lags the onset,
  # and for recorded takes the silence step below moves the start to the speech.
  start=(tokens[i-1]['at']+first)/2 if i else 0.0
  end=(last+tokens[j+1]['at'])/2 if j+1<len(tokens) else last+.16
  note=''
  if TAKES:
   # A token midpoint can fall in the silence beside the phrase. Move that edge to the
   # measured speech boundary: the phrase starts when the silence before it ends, and
   # ends when the silence after it starts. Only a silence that touches the phrase counts.
   quiet=silences(c['audio'])
   if i == 0:
    # The recorder usually keeps 150 ms of room tone before the opening word.
    # Measure it even when it is shorter than an ordinary within-line pause.
    leading = next((b for a, b in silences(c['audio'], .06) if a == 0 and b <= first + .05), None)
    if leading is not None:
     start = leading
     note += f' Opening word follows measured leading room tone ending at {leading:.2f}.'
   for a,b in quiet:
    if a<=start<b and b<=first+.05:note+=f' Start moved from {start:.2f} to the end of the measured silence {a:.2f}-{b:.2f}.';start=b
    if a<end<=b and a>=last-.05 and a>start:note+=f' End moved from {end:.2f} to the start of the measured silence {a:.2f}-{b:.2f}.';end=a
  if not TAKES:
   # A midpoint in a quiet gap can lead the next word. Move to the measured
   # end of that gap when the DTW centre independently places the word there.
   for quiet_start,quiet_end in silences(c['audio'],.06):
    if quiet_start<=start<quiet_end and quiet_end-start>=.12 and quiet_end<=first+.18:
     note+=f' Measured quiet from {quiet_start:.2f} to {quiet_end:.2f}; onset advanced from {start:.2f} to the first speech after the gap.'
     start=quiet_end
     break
  edge=acoustic_edges.get(c['key'])
  if edge and edge['audio']==c['binding']['audio']:
   start=edge['start']
   note+=' '+edge['reason']
  duration=c['binding']['samples']/c['binding']['rate'];start=max(0,min(start,duration-.03));end=min(duration,max(end,start+.03))
  result[c['key']]={'audio':c['binding']['audio'],'start':round(start,4),'end':round(end,4),'phrase':c['phrase'],'recognized':heard,'tokens':tokens[i:j+1],'receipt':str(path.relative_to(P)),'reason':basis+' Boundaries are midpoints between adjacent lexical token centres; no uniform reading-speed estimate.'+note+' Advisory only.'}
  old=c.get('interval');old_start=old['start']/c['binding']['rate'] if old else None
  comparisons.append({'key':c['key'],'native_start':old_start,'dtw_start':start,'delta':None if old_start is None else round(start-old_start,3)})
((REVIEW/'advisory-overrides.json') if TAKES else (P/'build/advisory-overrides.json')).write_text(json.dumps(result,indent=2)+'\n')
(REVIEW/'timing-comparison.json').write_text(json.dumps(comparisons,indent=2)+'\n')
(REVIEW/'timing-unresolved.json').write_text(json.dumps(unresolved,indent=2)+'\n')
print('Prepared',len(result),'advisory timings. Unresolved:',json.dumps(unresolved,indent=2))

raise SystemExit(1 if unresolved else 0)
````

</details>

<details><summary>build/review/recognition-substitutions.json</summary>

````text
{
  "long/draft/l01-shelf-02/focus-2": [
    "box two holds a spare bolt",
    1,
    "The timing recognizer rendered the final word \u201cbolt\u201d."
  ],
  "long/draft/l01-shelf-06/focus-1": [
    "box to has a red tag",
    1,
    "The timing recognizer used the homophone \u201cto\u201d for two."
  ],
  "long/draft/l01-worlds-01/focus-1": [
    "World that",
    1,
    "The timing recognizer merged the letter A with the surrounding sounds and wrote \u201cthat\u201d. The matching occurrence introduces the left table."
  ],
  "long/draft/l01-worlds-02/focus-2": [
    "spare bowl",
    1,
    "The timing recognizer rendered bulb as \u201cbowl\u201d."
  ],
  "long/draft/l01-worlds-04/focus-1": [
    "box 2 contains a bull",
    1,
    "The timing recognizer used a digit and lost the last consonant of bulb."
  ],
  "long/draft/l01-worlds-05/focus-1": [
    "Box1 had its tag",
    1,
    "The recognizer joined the name and the numeral."
  ],
  "long/draft/l01-exception-03/focus-1": [
    "one count for example",
    1,
    "The recognizer split the term counterexample."
  ],
  "long/draft/l01-encoding-01/focus-1": [
    "Bin 1",
    1,
    "The timing recognizer wrote the box number as a digit."
  ],
  "long/draft/l01-encoding-03/focus-1": [
    "second no",
    1,
    "The timing recognizer placed the final t of note with the following word."
  ],
  "long/draft/l01-encoding-05/focus-1": [
    "Box1 holds a spare",
    1,
    "The timing recognizer wrote the name and digit together."
  ],
  "long/draft/l01-closed-04/focus-1": [
    "world that",
    1,
    "The second sentence names World A. This timing recognizer rendered the letter as \u201cthat\u201d."
  ],
  "long/draft/l01-closed-07/focus-1": [
    "World",
    1,
    "World A opens the line. The timing recognizer omitted the letter. Its following token is \u201cstill\u201d."
  ],
  "long/draft/l01-extra-03/focus-1": [
    "sparing box one",
    1,
    "The timing recognizer joined spare and in."
  ],
  "short/draft/l01-short-story-01/focus-2": [
    "Every box with the red tag",
    1,
    "The timing recognizer changed the unstressed article."
  ],
  "short/draft/l01-short-story-04/focus-2": [
    "Every tag box",
    1,
    "The timing recognizer dropped the final consonant of tagged before box."
  ]
}
````

</details>

<details><summary>build/review/acoustic-edges.json</summary>

````text
{
  "long/draft/l01-worlds-03/focus-1": {
    "audio": "384aa6fabe82dab6d67a3d95d941b7e0aae702861bf0b2330a4ecb990f3c8eb2",
    "start": 1.405,
    "reason": "On the selected clip the original 1.160 s midpoint fell in the tail of \u201ctables\u201d before a pause. Five-millisecond RMS windows rise from 27 at 1.395 s and 123 at 1.400 s to 2611 at 1.405 s, the onset of \u201cbox\u201d. Both clip and continuous-audio recognizers place the centre of that word at 1.52\u20131.54 s."
  }
}
````

</details>

<details><summary>build/check_art.mjs</summary>

````text
import {chromium} from '../../../../nibli-learn/node_modules/playwright/index.mjs';
import {readdir,readFile,writeFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
const dir=fileURLToPath(new URL('./cards/',import.meta.url));
const browser=await chromium.launch({executablePath:'/nix/store/fqriy9vihl23l4md56qgiks8z0d2xdlw-chromium-156.0.8078.79/bin/chromium',headless:true});
const page=await browser.newPage();const results=[];
try{for(const name of await readdir(dir)){
 if(!name.endsWith('.svg')||name.startsWith('pg-'))continue;
 await page.goto('file://'+dir+name);await page.evaluate(()=>document.fonts.ready);
 const result=await page.evaluate(()=>{const svg=document.querySelector('svg');const w=svg.viewBox.baseVal.width,h=svg.viewBox.baseVal.height;return [...document.querySelectorAll('text')].map(e=>{const b=e.getBBox();return {id:e.id,text:e.textContent,box:[b.x,b.y,b.width,b.height],outside:b.x<0||b.y<0||b.x+b.width>w||b.y+b.height>h};});});
 const problems=result.filter(x=>x.outside);
 for (let i=0;i<result.length;i++) for (const other of result.slice(i+1)){
    const [x,y,w,h]=result[i].box, [xx,yy,ww,hh]=other.box;
    if(Math.min(x+w,xx+ww)-Math.max(x,xx)>3 && Math.min(y+h,yy+hh)-Math.max(y,yy)>5)
        problems.push({overlap:[result[i].id,other.id]});
 }
 results.push({name,text:result,problems});
}
await writeFile(new URL('./art-checks.json',import.meta.url),JSON.stringify(results,null,2)+'\n');const failures=results.filter(x=>x.problems.length);console.log(JSON.stringify(failures,null,2));if(failures.length)process.exitCode=1;
}finally{await browser.close();}
````

</details>

<details><summary>build/check_delivery.py</summary>

````text
"""Inspect the actual diagnostic MP4s, native receipts and caption timelines."""
import hashlib,json,math,os,re,struct,subprocess,tomllib
from pathlib import Path
P=Path(__file__).resolve().parents[1]
# L01_VOICE=takes inspects the recorded-voice review copies; the default is the draft voice.
VOICE='takes' if os.environ.get('L01_VOICE')=='takes' else 'draft'
out=P/('build/review/recorded-voice' if VOICE=='takes' else 'build/review');config=tomllib.loads((P/'vidni.toml').read_text())
def run(args):
    r=subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    if r.returncode:raise RuntimeError(' '.join(args)+': '+r.stderr[-2000:])
    return r
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
reports=[]
for cut,size in [('long',[1920,1080]),('short',[1080,1920])]:
    video=P/f'build/cues/full/{cut}-{VOICE}.review.mp4'
    receipt=json.loads(video.with_suffix('.json').read_text())
    timeline=json.loads((out/f'{cut}-timeline.json').read_text())
    current_cues=json.loads((out/f'{cut}-cues.json').read_text())
    for encoded,current in zip(receipt['emphasis'],current_cues,strict=True):
        for field in ('key','binding','interval','display'):
            assert encoded[field]==current[field],(cut,field,current['key'])

    probe=json.loads(run(['ffprobe','-v','error','-show_streams','-show_format','-of','json',str(video)]).stdout)
    vs=next(s for s in probe['streams'] if s['codec_type']=='video')
    au=next(s for s in probe['streams'] if s['codec_type']=='audio')
    assert vs['codec_name']=='h264' and [vs['width'],vs['height']]==size
    assert vs['avg_frame_rate']=='30/1' and vs['pix_fmt']=='yuv420p'
    assert au['codec_name']=='aac' and au['sample_rate']=='48000' and au['channels']==2
    assert abs(float(probe['format']['duration'])-timeline['total'])<.06
    duration=float(probe['format']['duration'])
    if cut=='long': assert duration<=13*60
    if cut=='short' and VOICE=='draft': assert 45<=duration<=60

    assert receipt['frames']==math.ceil(timeline['total']*30)
    # The native encoder uses -shortest. Audio can end between video frames,
    # trimming one final tail frame. Measure reading holds on encoded frames
    # and require every spoken interval and caption to fit the actual video.
    trim=receipt['frames']-int(vs['nb_frames']);assert trim in (0,1)
    assert sha(video)==receipt['sha256'] and receipt['kind']=='diagnostic-review' and receipt['voice']==VOICE
    assert len(receipt['emphasis'])==json.loads((P/'build/writing.json').read_text())['cuts'][cut]['cues']
    shortened=[]
    for cue in receipt['emphasis']:
        assert cue['interval'] is not None and not cue['verified']
        display=cue['display']; encoded_end=min(display['end'],int(vs['nb_frames']))
        spoken_end=math.ceil((cue['line_start']+cue['interval']['end']/cue['binding']['rate'])*30-1e-9)
        assert spoken_end<=encoded_end and display['end']<=receipt['frames']
        if encoded_end-display['start']<90 or display['cutoff']:
            assert display['cutoff'] in ('scene change removes the target','end of cut')
            shortened.append({'key':cue['key'],'phrase':cue['phrase'],'reason':display['cutoff'],
                              'start_frame':display['start'],'encoded_end_frame':encoded_end,
                              'encoded_seconds':(encoded_end-display['start'])/30,'spoken_end_frame':spoken_end})
        assert sha(Path(cue['audio']))==cue['binding']['audio']
    captions=[c for s in timeline['sentences'] for c in s['cues']]
    last=0
    for c in captions:
        assert last<=c['start']<c['end']<=float(vs['duration'])
        assert len(c['text'])/(c['end']-c['start'])<=20
        last=c['end']
    for ext in ['srt','vtt']:
        f=video.with_suffix('.en.'+ext)
        content=f.read_text()
        assert content.count(' --> ')==len(captions)
        for c in captions:assert c['text'] in content
    decoded=run(['ffmpeg','-nostdin','-v','error','-xerror','-err_detect','explode','-i',str(video),'-f','null','-'])
    assert not decoded.stderr.strip(),decoded.stderr
    atoms=[];position=0;size_bytes=video.stat().st_size
    with video.open('rb') as stream:
        while position<size_bytes:
            atom_size,atom=struct.unpack('>I4s',stream.read(8))
            assert atom_size>=8 and position+atom_size<=size_bytes,(cut,atom,position,atom_size)
            atoms.append(atom.decode());position+=atom_size;stream.seek(position)
    assert position==size_bytes and atoms[0]=='ftyp' and atoms.index('moov')<atoms.index('mdat')

    level=run(['ffmpeg','-hide_banner','-nostats','-i',str(video),'-vn','-af','loudnorm=I=-14:TP=-2:LRA=11:print_format=json','-f','null','-']).stderr
    loud=json.loads(level[level.rfind('{'):level.rfind('}')+1])
    assert -14.8<=float(loud['input_i'])<=-13.2,loud
    assert float(loud['input_tp'])<=-1.5,loud
    chapters=[];seen=set()
    for s in timeline['sentences']:
        if s['segment'] in seen:continue
        seen.add(s['segment']);title=config['sections'][s['segment']]['chapter']
        if title:
            at=0 if not chapters else math.floor(s['start'])
            chapters.append({'seconds':at,'timestamp':f'{at//60:02}:{at%60:02}','title':title,'exact_start':s['start']})
    (out/f'{cut}-chapters.json').write_text(json.dumps(chapters,indent=2)+'\n')
    if chapters:(P/f'build/cues/full/{cut}-{VOICE}.review.chapters.txt').write_text('\n'.join(f"{c['timestamp']} {c['title']}" for c in chapters)+'\n')
    reports.append({'cut':cut,'path':str(video.relative_to(P)),'sha256':receipt['sha256'],'bytes':video.stat().st_size,'timeline_seconds':timeline['total'],'container_seconds':float(probe['format']['duration']),'size':size,'fps':30,'rendered_frames':receipt['frames'],'encoded_frames':int(vs['nb_frames']),'mux_trimmed_tail_frames':trim,'video':'h264/yuv420p','audio':'aac/48000Hz/stereo','integrated_lufs':float(loud['input_i']),'true_peak_dbtp':float(loud['input_tp']),'captions':len(captions),'max_caption_cps':max(len(c['text'])/(c['end']-c['start']) for c in captions),'chapters':chapters,'cues':len(receipt['emphasis']),'all_highlights_at_least_3_seconds':True,'full_decode':True,'owner_verified':False})
    report=reports[-1]
    report['mp4_atoms']=atoms
    report['fast_start']=True
    report['all_highlights_at_least_3_seconds']=not shortened
    report['shortened_holds']=shortened
    if cut=='short':
        report['short_meets_45_to_60_second_target']=45<=float(probe['format']['duration'])<=60
    print(cut,'media PASS',timeline['total'],'seconds,',len(captions),'captions,',loud['input_i'],'LUFS,',len(shortened),'shortened holds',flush=True)
assert not (P/'cues.lock').exists()
(out/'media-checks.json').write_text(json.dumps({'all_passed':True,'kind':('recorded-voice' if VOICE=='takes' else 'synthetic')+' diagnostic review, not owner approval','cuts':reports},indent=2)+'\n')
````

</details>

<details><summary>build/produce.sh</summary>

````text
#!/usr/bin/env bash
# Run from the pinned Vidni Nix development shell.
set -euo pipefail
project=$(cd "$(dirname "$0")/.." && pwd)
repo=$(cd "$project/../.." && pwd)
cd "$repo"
export VIDNI_VOICES="$VIDNI_PINNED_VOICES"
: "${VIDNI_ASSISTANT:?run Vidni in assistant mode}"
vidni=./target/release/vidni
audit=./target/debug/vidni-l01-audit
case "$1" in
  propose) "$vidni" cues propose "$project" --voice draft > "$project/build/propose.log" 2>&1 ;;
  dump) "$audit" dump > "$project/build/dump.log" 2>&1 ;;
  align) python3 "$project/build/align_dtw.py" > "$project/build/dtw.log" 2>&1 ;;
  apply) python3 "$project/build/prepare_timings.py" && "$audit" apply ;;
  sample) "$audit" sample ;;
  preview) "$vidni" cues preview "$project" --voice draft > "$project/build/render.log" 2>&1 ;;
  art) node "$project/build/check_art.mjs" ;;
  hear) "$vidni" hear "$project" > "$project/build/hear.log" 2>&1 ;;
  media) python3 "$project/build/check_delivery.py" ;;
  geometry) ./target/debug/l01-geometry ;;
  verify-long|verify-short)
    cut=${1#verify-}
    review="$project/build/review"
    sh "$project/build/python-media" "$review/check_encoded.py" "$cut"
    whisper-cli -m "$VIDNI_WHISPER_MODEL" -f "$review/independent/$cut-decoded.wav" -ojf -ng -nfa -t 5 -dtw base.en -of "$review/independent/$cut-mux-dtw" > "$review/independent/$cut-whisper.log" 2>&1
    python3 "$review/independent/compare.py" "$project/build/cues/full/$cut-draft.review.json" "$review/independent/$cut-mux-dtw.json" > "$review/independent/$cut-timing.txt"
    ;;
  *) exit 2 ;;
esac
````

</details>

<details><summary>build/python-media</summary>

````text
#!/bin/sh
export PYTHONPATH=/nix/store/9ssj9zy5nl7wm9jxzn65iykdq6mm3xpc-python3.14-numpy-2.5.3/lib/python3.14/site-packages:/nix/store/b2nrcnylfq9mq6r3j31q5pl3ydgfhm22-python3.14-pillow-12.3.0/lib/python3.14/site-packages:/nix/store/p42dvyk0pypicjxq45m25m01mshdi88s-python3.14-scipy-1.18.1/lib/python3.14/site-packages
exec /nix/store/xahxrjs30p3mw0a42bqg9ikgkikskw8m-python3-3.14.8/bin/python3 "$@"
````

</details>

<details><summary>build/native/Cargo.toml</summary>

````text
[package]
name = "vidni-l01-audit"
version = "0.0.0"
edition = "2024"

[workspace]

[dependencies]
vidni-core = { path = "../../../../crates/vidni-core" }
vidni-media = { path = "../../../../crates/vidni-media" }
serde_json = "1.0.154"

[profile.dev.package."*"]
opt-level = 2
````

</details>

<details><summary>build/native/Cargo.lock</summary>

````text
# This file is automatically @generated by Cargo.
# It is not intended for manual editing.
version = 4

[[package]]
name = "adler2"
version = "2.0.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "320119579fcad9c21884f5c4861d16174d0e06250625266f50fe6898340abefa"

[[package]]
name = "aho-corasick"
version = "1.1.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c982642fa9e8606056828ee9a8505737230110bb1099153c79efe865c59d12ba"
dependencies = [
 "memchr",
]

[[package]]
name = "arrayref"
version = "0.3.9"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "76a2e8124351fda1ef8aaaa3bbd7ebbcb486bbcd4225aca0aa0d84bb2db8fecb"

[[package]]
name = "arrayvec"
version = "0.7.8"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d3fb67a6e08acf24fdeccbac2cb6ac4305825bd1f117462e0e6f2f193345ad56"

[[package]]
name = "autocfg"
version = "1.5.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f2032f911046de80f0a198e0901378627c33f59ea0ac00e363d481118bd70a53"

[[package]]
name = "base64"
version = "0.23.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ac07cdecf99051d9a5238b80f35af32cdeba5b336e55d957b318b50137e18da5"

[[package]]
name = "bincode"
version = "1.3.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b1f45e9417d87227c7a56d22e471c6206462cba514c7590c09aff4cf6d1ddcad"
dependencies = [
 "serde",
]

[[package]]
name = "bit-set"
version = "0.8.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "08807e080ed7f9d5433fa9b275196cfc35414f66a0c79d864dc51a0d825231a3"
dependencies = [
 "bit-vec",
]

[[package]]
name = "bit-vec"
version = "0.8.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5e764a1d40d510daf35e07be9eb06e75770908c27d411ee6c92109c9840eaaf7"

[[package]]
name = "bitflags"
version = "2.13.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3ded4057c258ba199e2d26386d3af3780957ecaee6c4ef4041c6b4b8b97c0b06"

[[package]]
name = "block-buffer"
version = "0.12.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d2f6c7dbe95a6ed67ad9f18e57daf93a2f034c524b99fd2b76d18fdfeb6660aa"
dependencies = [
 "hybrid-array",
]

[[package]]
name = "bytemuck"
version = "1.25.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "95832e849adfb21180ccb6826a99da14e5d266ae5c2e668e1602cf234f153797"
dependencies = [
 "bytemuck_derive",
]

[[package]]
name = "bytemuck_derive"
version = "1.12.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6a1f896587b6f2c069c73d2f0913e2d590c3990285cd2f0b6aa02b786b4c679c"
dependencies = [
 "proc-macro2",
 "quote",
 "syn",
]

[[package]]
name = "cfg-if"
version = "1.0.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4e7648175b45a9a48536d676f68d918270699102aa8dab5496df06904c914600"

[[package]]
name = "cfg_aliases"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f079e83a288787bcd14a6aea84cee5c87a67c5a3e660c30f557a3d24761b3527"

[[package]]
name = "command-fds"
version = "0.3.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1b60b5124979fccd9addd89d8b97a1d6eebb4950694520c75ddd722535ea443f"
dependencies = [
 "nix",
 "thiserror",
]

[[package]]
name = "const-oid"
version = "0.10.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "be95d4a884358a21a199689323c29e9256b4a1b315e22f183d155422041d3a9a"

[[package]]
name = "core_maths"
version = "0.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "77745e017f5edba1a9c1d854f6f3a52dac8a12dd5af5d2f54aecf61e43d80d30"
dependencies = [
 "libm",
]

[[package]]
name = "cosmic-text"
version = "0.19.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "be17b688510d934ce13f48a2beba700e11583e281e0fda99c22bb256a14eda73"
dependencies = [
 "bitflags",
 "fontdb 0.23.0",
 "harfrust 0.5.2",
 "linebender_resource_handle",
 "log",
 "rangemap",
 "rustc-hash",
 "self_cell",
 "skrifa 0.40.0",
 "smol_str",
 "swash",
 "sys-locale",
 "unicode-bidi",
 "unicode-linebreak",
 "unicode-script",
 "unicode-segmentation",
]

[[package]]
name = "cpufeatures"
version = "0.3.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5ca28b0ae3115b884660db4118d803791fd6756b6e88f39c0f3f7859060d7566"
dependencies = [
 "libc",
]

[[package]]
name = "crc32fast"
version = "1.5.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2b929dd2a135771f40afabd1073f85eed59c800b7c61901e5c254270497dad64"
dependencies = [
 "cfg-if",
]

[[package]]
name = "crypto-common"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ce6e4c961d6cd6c9a86db418387425e8bdeaf05b3c8bc1411e6dca4c252f1453"
dependencies = [
 "hybrid-array",
]

[[package]]
name = "data-url"
version = "0.3.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "be1e0bca6c3637f992fc1cc7cbc52a78c1ef6db076dbf1059c4323d6a2048376"

[[package]]
name = "deranged"
version = "0.5.9"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9e9de72ce2ad1f90dc62fa25f0f430ef85eb4b0d8fa0be4f30373bc40a21d28e"

[[package]]
name = "digest"
version = "0.11.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f1dd6dbb5841937940781866fa1281a1ff7bd3bf827091440879f9994983d5c2"
dependencies = [
 "block-buffer",
 "const-oid",
 "crypto-common",
]

[[package]]
name = "dyn-clone"
version = "1.0.20"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d0881ea181b1df73ff77ffaaf9c7544ecc11e82fba9b5f27b262a3c73a332555"

[[package]]
name = "equivalent"
version = "1.0.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "00d174d5400e5e8fd687ad1049e2f578285fa914201b1af7e8b112a4546bd826"

[[package]]
name = "errno"
version = "0.3.15"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e35d6e78f4cebb90e51d543db8fe41528851d6deeef6ef21ebd4bfdc1e784776"
dependencies = [
 "libc",
 "windows-sys",
]

[[package]]
name = "euclid"
version = "0.22.14"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f1a05365e3b1c6d1650318537c7460c6923f1abdd272ad6842baa2b509957a06"
dependencies = [
 "num-traits",
]

[[package]]
name = "fancy-regex"
version = "0.16.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "998b056554fbe42e03ae0e152895cd1a7e1002aec800fdc6635d20270260c46f"
dependencies = [
 "bit-set",
 "regex-automata",
 "regex-syntax",
]

[[package]]
name = "fastrand"
version = "2.5.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "da7c62ceae207dd37ea5b845da6a0696c799f85e97da1ab5b7910be3c1c80223"

[[package]]
name = "fdeflate"
version = "0.3.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1e6853b52649d4ac5c0bd02320cddc5ba956bdb407c4b75a2c6b75bf51500f8c"
dependencies = [
 "simd-adler32",
]

[[package]]
name = "flate2"
version = "1.1.11"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "626d4928326b646e70f65ed36fc7cf9f206bdb68a0019ee7c6b4709da4e084c4"
dependencies = [
 "crc32fast",
 "miniz_oxide 0.9.1",
 "zlib-rs",
]

[[package]]
name = "float-cmp"
version = "0.9.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "98de4bbd547a563b716d8dfa9aad1cb19bfab00f4fa09a6a4ed21dbcf44ce9c4"

[[package]]
name = "fnv"
version = "1.0.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3f9eec918d3f24069decb9af1554cad7c880e2da24a9afd88aca000531ab82c1"

[[package]]
name = "font-types"
version = "0.11.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5b38ad915f6dadd993ced50848a8291a543bd41ca62bc10740d5e64e2ab4cfd7"
dependencies = [
 "bytemuck",
]

[[package]]
name = "font-types"
version = "0.12.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "835ae9d781464a79026cde387f9cbc650c9a4909d7cf7e658b127e3c35d2f35d"
dependencies = [
 "bytemuck",
]

[[package]]
name = "fontdb"
version = "0.23.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "457e789b3d1202543297a350643cf459f836cade38934e7a4cf6a39e7cde2905"
dependencies = [
 "log",
 "memmap2",
 "slotmap",
 "tinyvec",
 "ttf-parser",
]

[[package]]
name = "fontdb"
version = "0.24.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2660c5e9157bf76d2db1294e4a9feba604ef610819a3b591088d0d8392a3290f"
dependencies = [
 "log",
 "slotmap",
 "tinyvec",
]

[[package]]
name = "getrandom"
version = "0.4.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "300e883d756b2e4ec94e02791f39b04b522276138852cfc41d9fb7e904106099"
dependencies = [
 "cfg-if",
 "libc",
 "r-efi",
]

[[package]]
name = "harfrust"
version = "0.5.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9da2e5ae821f6e96664977bf974d6d6a2d6682f9ccee23e62ec1d134246845f9"
dependencies = [
 "bitflags",
 "bytemuck",
 "core_maths",
 "read-fonts 0.37.0",
 "smallvec",
]

[[package]]
name = "harfrust"
version = "0.12.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c03d949a14aa089bbb282f7dd76a498a7f684428e4257202efc119ec010376f9"
dependencies = [
 "bitflags",
 "bytemuck",
 "read-fonts 0.41.0",
 "smallvec",
]

[[package]]
name = "hashbrown"
version = "0.17.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ed5909b6e89a2db4456e54cd5f673791d7eca6732202bbf2a9cc504fe2f9b84a"

[[package]]
name = "hound"
version = "3.5.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "62adaabb884c94955b19907d60019f4e145d091c75345379e70d1ee696f7854f"

[[package]]
name = "hybrid-array"
version = "0.4.15"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "27f864f10dfb56725ce5ce5472bc52252c8f93a4ab86327122cebf62c5f59a17"
dependencies = [
 "typenum",
]

[[package]]
name = "imagesize"
version = "0.15.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "65b27460c2c92b037f3f94c538ed9a3342f3fdf923606781629ccb35f82d042a"

[[package]]
name = "indexmap"
version = "2.14.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cc4e190f5d26ca7051642629da2c52fc03bde85a03197c99408dcd291734c855"
dependencies = [
 "equivalent",
 "hashbrown",
]

[[package]]
name = "itoa"
version = "1.0.19"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4"

[[package]]
name = "kurbo"
version = "0.13.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4b60dfc32f652b926df6192e55525b16d186c69d47876c3ead4da5cc9f8450e2"
dependencies = [
 "arrayvec",
 "euclid",
 "polycool",
 "smallvec",
]

[[package]]
name = "libc"
version = "0.2.191"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "65cd87c9a6d60536580b316ad985726104730a5151c99845f2490428ef91240a"

[[package]]
name = "libm"
version = "0.2.16"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b6d2cec3eae94f9f509c767b45932f1ada8350c4bdb85af2fcab4a3c14807981"

[[package]]
name = "linebender_resource_handle"
version = "0.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d4a5ff6bcca6c4867b1c4fd4ef63e4db7436ef363e0ad7531d1558856bae64f4"

[[package]]
name = "linked-hash-map"
version = "0.5.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0717cef1bc8b636c6e1c1bbdefc09e6322da8a9321966e8928ef80d20f7f770f"

[[package]]
name = "linux-raw-sys"
version = "0.12.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "32a66949e030da00e8c7d4434b251670a91556f4144941d37452769c25d58a53"

[[package]]
name = "log"
version = "0.4.35"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5d15f86d12da44cd8d4ec3c73984537eb7f4cadcb9776a575a0a8a05ca11005c"

[[package]]
name = "memchr"
version = "2.8.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cf8baf1c55e62ffcace7a9f06f4bd9cd3f0c4beb022d3b367256b91b87513d98"

[[package]]
name = "memmap2"
version = "0.9.12"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6b0ca1155a9ecc25aa12e8313a119f32edf0255fea2f44839c4ac0a12b2ac157"
dependencies = [
 "libc",
]

[[package]]
name = "miniz_oxide"
version = "0.8.9"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1fa76a2c86f704bdb222d66965fb3d63269ce38518b83cb0575fca855ebb6316"
dependencies = [
 "adler2",
 "simd-adler32",
]

[[package]]
name = "miniz_oxide"
version = "0.9.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b63fbc4a50860e98e7b2aa7804ded1db5cbc3aff9193adaff57a6931bf7c4b4c"
dependencies = [
 "adler2",
 "simd-adler32",
]

[[package]]
name = "nix"
version = "0.31.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cf20d2fde8ff38632c426f1165ed7436270b44f199fc55284c38276f9db47c3d"
dependencies = [
 "bitflags",
 "cfg-if",
 "cfg_aliases",
 "libc",
]

[[package]]
name = "num-conv"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "521739c6d2bac4aa25192232afe6841231376b2b26d4d9fae5ecf8ca5772e441"

[[package]]
name = "num-traits"
version = "0.2.19"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "071dfc062690e90b734c0b2273ce72ad0ffa95f0c74596bc250dcfd960262841"
dependencies = [
 "autocfg",
]

[[package]]
name = "once_cell"
version = "1.21.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9f7c3e4beb33f85d45ae3e3a1792185706c8e16d043238c593331cc7cd313b50"

[[package]]
name = "pico-args"
version = "0.5.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5be167a7af36ee22fe3115051bc51f6e6c7054c9348e28deb4f49bd6f705a315"

[[package]]
name = "plist"
version = "1.10.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "327a4cb2ad49dc48adfdc9da89e22c64d488b508c67a044d71ba729e4521a285"
dependencies = [
 "base64",
 "indexmap",
 "quick-xml",
 "serde",
 "time",
]

[[package]]
name = "png"
version = "0.18.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "60769b8b31b2a9f263dae2776c37b1b28ae246943cf719eb6946a1db05128a61"
dependencies = [
 "bitflags",
 "crc32fast",
 "fdeflate",
 "flate2",
 "miniz_oxide 0.8.9",
]

[[package]]
name = "polycool"
version = "0.4.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "50596ddc09eb5ad5f75cacd40209568e66df71baf86e1499a0e99c4cff12a5a6"
dependencies = [
 "arrayvec",
]

[[package]]
name = "powerfmt"
version = "0.2.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4a6394b9e965e73d0a289ee54f589087e2c676aedf60885baf52c76b771e4958"

[[package]]
name = "proc-macro2"
version = "1.0.107"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "985e7ec9bb745e6ce6535b544d84d6cd6f7ad8bd711c398938ae983b91a766d9"
dependencies = [
 "unicode-ident",
]

[[package]]
name = "quick-xml"
version = "0.42.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "41b1177fdf999d2321d3fb46ff47159d9c1fb9ad66a4879f8c50a0b504615e9b"
dependencies = [
 "memchr",
]

[[package]]
name = "quote"
version = "1.0.47"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1fbf4db142a473a8d80c26bbf18454ed458bf8d26c8219c331daecfdbd079001"
dependencies = [
 "proc-macro2",
]

[[package]]
name = "r-efi"
version = "6.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f8dcc9c7d52a811697d2151c701e0d08956f92b0e24136cf4cf27b57a6a0d9bf"

[[package]]
name = "rangemap"
version = "1.8.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a611d15b50743feb4c76b7d03edcb0e64f399c26961e4efe6975bc398be6aa3d"

[[package]]
name = "read-fonts"
version = "0.37.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7b634fabf032fab15307ffd272149b622260f55974d9fad689292a5d33df02e5"
dependencies = [
 "bytemuck",
 "core_maths",
 "font-types 0.11.3",
]

[[package]]
name = "read-fonts"
version = "0.41.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "046a7d674daf459825b32f5062056d6882db0d2f5a479fbd76ccfc870ac18709"
dependencies = [
 "bytemuck",
 "font-types 0.12.7",
 "once_cell",
]

[[package]]
name = "ref-cast"
version = "1.0.27"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7e440fb4e4b4147295338efb76001ab9e4efc0e5839df2c47fc5ac2381d365c3"
dependencies = [
 "ref-cast-impl",
]

[[package]]
name = "ref-cast-impl"
version = "1.0.27"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "92ecd8964f8453721699a1ed72037b0db49ce2f5a5138486ee89bed6f67cdf3a"
dependencies = [
 "proc-macro2",
 "quote",
 "syn",
]

[[package]]
name = "regex"
version = "1.13.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f020237b6c8eed93db2e2cb53c00c60a8e1bc73da7d073199a1180401450218d"
dependencies = [
 "aho-corasick",
 "memchr",
 "regex-automata",
 "regex-syntax",
]

[[package]]
name = "regex-automata"
version = "0.4.18"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ad8553b9b26413251cbf30e620595c7a41b3887f03da04579c0e6b0d6a06b4b2"
dependencies = [
 "aho-corasick",
 "memchr",
 "regex-syntax",
]

[[package]]
name = "regex-syntax"
version = "0.8.11"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d6f6ff9a378485b298a5286656da665ba74413d36db0979633275d2e708145d4"

[[package]]
name = "regress"
version = "0.12.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "32eef8b209c3c1c15dbad02c1f30f9539f00dc7253e0cbcdaae442a50a09d7c1"
dependencies = [
 "memchr",
]

[[package]]
name = "resvg"
version = "0.49.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "1572844b6727a1bf842190e9947641a68ac44bed83f50afb4bd1407a2564bee8"
dependencies = [
 "bytemuck",
 "log",
 "pico-args",
 "rgb",
 "svgtypes",
 "tiny-skia",
 "usvg",
]

[[package]]
name = "rgb"
version = "0.8.53"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "47b34b781b31e5d73e9fbc8689c70551fd1ade9a19e3e28cfec8580a79290cc4"
dependencies = [
 "bytemuck",
]

[[package]]
name = "roxmltree"
version = "0.21.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9da7f59328b09405b181fee1018925fad50f157afb43c0c0f5c522c256dd5907"
dependencies = [
 "memchr",
]

[[package]]
name = "rustc-hash"
version = "2.1.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6b1e7f9a428571be2dc5bc0505c13fb6bf936822b894ec87abf8a08a4e51742d"

[[package]]
name = "rustix"
version = "1.1.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e5e76742e5294153d4dde1207dbec5bdd81eef6fabdc0d2118babadabfd858aa"
dependencies = [
 "bitflags",
 "errno",
 "libc",
 "linux-raw-sys",
 "windows-sys",
]

[[package]]
name = "same-file"
version = "1.0.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "93fc1dc3aaa9bfed95e02e6eadabb4baf7e3078b0bd1b4d7b6b0b68378900502"
dependencies = [
 "winapi-util",
]

[[package]]
name = "schemars"
version = "1.2.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ab508826f74a77ca9d5aba6ff19b522583ee3eaf28a19384ff3d0e5835fadf6e"
dependencies = [
 "dyn-clone",
 "ref-cast",
 "schemars_derive",
 "serde",
 "serde_json",
]

[[package]]
name = "schemars_derive"
version = "1.2.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e1c3a92094fa7d61aa124645844facb6b554dfc797136d0f5fd1f890e2bffc69"
dependencies = [
 "proc-macro2",
 "quote",
 "serde_derive_internals",
 "syn",
]

[[package]]
name = "self_cell"
version = "1.3.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "2ab42ca02749e120097e328d91d415325bdf43b1c72c4c8badf37375fe40a813"

[[package]]
name = "serde"
version = "1.0.229"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4148590afebada386688f18773da617792bf2ef03ffc1e4cbd2b1d45b023e0ba"
dependencies = [
 "serde_core",
 "serde_derive",
]

[[package]]
name = "serde_core"
version = "1.0.229"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "67dca2c9c51e58a4791a4b1ed58308b39c64224d349a935ab5039aa360942a48"
dependencies = [
 "serde_derive",
]

[[package]]
name = "serde_derive"
version = "1.0.229"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e7a5d71263a5a7d47b41f6b3f06ba276f10cc18b0931f1799f710578e2309348"
dependencies = [
 "proc-macro2",
 "quote",
 "syn",
]

[[package]]
name = "serde_derive_internals"
version = "0.30.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f852137cce035d6a4df67ccce505ff6b3e9fd3a10e3e52b24dc71e650bb1a9bd"
dependencies = [
 "proc-macro2",
 "quote",
 "syn",
]

[[package]]
name = "serde_json"
version = "1.0.154"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "e7e9cc8b1b85264074fbcc02a88680c4096b1e47df8f739dceb03bf482f04bd6"
dependencies = [
 "itoa",
 "memchr",
 "serde",
 "serde_core",
 "zmij",
]

[[package]]
name = "serde_spanned"
version = "1.1.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9c187e0a369471c550af028cba56d4f4fa2a489ad28151ae95a4d340a2a8b782"
dependencies = [
 "serde_core",
]

[[package]]
name = "sha2"
version = "0.11.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "47d7069beb7d6ac7b9acd1039986e73443f24234f41074da099d6f994ac9ad19"
dependencies = [
 "cfg-if",
 "cpufeatures",
 "digest",
]

[[package]]
name = "simd-adler32"
version = "0.3.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3a219298ac11a56ea9a6d2120044824d6f01aeb034955e7af7bc16858527deea"

[[package]]
name = "simplecss"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7a9c6883ca9c3c7c90e888de77b7a5c849c779d25d74a1269b0218b14e8b136c"
dependencies = [
 "log",
]

[[package]]
name = "siphasher"
version = "1.0.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "33f4fe9184a62d842c9ef383018f3306d8ba224fd9d836f56d7288308847c256"

[[package]]
name = "skrifa"
version = "0.40.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7fbdfe3d2475fbd7ddd1f3e5cf8288a30eb3e5f95832829570cd88115a7434ac"
dependencies = [
 "bytemuck",
 "read-fonts 0.37.0",
]

[[package]]
name = "skrifa"
version = "0.44.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "819ab7d62b1d3e72d9d9dea5650bac30424f9111364bb94928dbf5ecad1baa68"
dependencies = [
 "bytemuck",
 "read-fonts 0.41.0",
]

[[package]]
name = "slotmap"
version = "1.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "bdd58c3c93c3d278ca835519292445cb4b0d4dc59ccfdf7ceadaab3f8aeb4038"
dependencies = [
 "version_check",
]

[[package]]
name = "smallvec"
version = "1.16.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "149309498a5f7334b12ddae0cad8aba81ce785fe91755068867e017cf98fee46"

[[package]]
name = "smol_str"
version = "0.3.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "eeb7109d23f319619d4cc0de5464613c8b7b1a09db2774a58101459cf6be2f10"

[[package]]
name = "strict-num"
version = "0.1.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6637bab7722d379c8b41ba849228d680cc12d0a45ba1fa2b48f2a30577a06731"
dependencies = [
 "float-cmp",
]

[[package]]
name = "svgtypes"
version = "0.16.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9f12b12995e3638c70618c1facb1ce65302f6a6f706b675f07c58a5d7391120e"
dependencies = [
 "kurbo",
 "siphasher",
]

[[package]]
name = "swash"
version = "0.2.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6c2499c2d826531388872b2268718aed907a39bd785ab0dcfe57fab26283f92e"
dependencies = [
 "skrifa 0.44.0",
 "yazi",
 "zeno",
]

[[package]]
name = "syn"
version = "3.0.10"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4ae9ccbea3a7b0b09443036490c8f34a8b1b760fd345e5c0dae0aac718faea79"
dependencies = [
 "proc-macro2",
 "quote",
 "unicode-ident",
]

[[package]]
name = "syntect"
version = "5.3.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "656b45c05d95a5704399aeef6bd0ddec7b2b3531b7c9e900abbf7c4d2190c925"
dependencies = [
 "bincode",
 "fancy-regex",
 "flate2",
 "fnv",
 "once_cell",
 "plist",
 "regex-syntax",
 "serde",
 "serde_derive",
 "serde_json",
 "thiserror",
 "walkdir",
 "yaml-rust",
]

[[package]]
name = "sys-locale"
version = "0.3.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "8eab9a99a024a169fe8a903cf9d4a3b3601109bcc13bd9e3c6fff259138626c4"
dependencies = [
 "libc",
]

[[package]]
name = "tempfile"
version = "3.27.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "32497e9a4c7b38532efcdebeef879707aa9f794296a4f0244f6f69e9bc8574bd"
dependencies = [
 "fastrand",
 "getrandom",
 "once_cell",
 "rustix",
 "windows-sys",
]

[[package]]
name = "thiserror"
version = "2.0.21"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "09e52cb86a36cede5cb101bf8908837b3e4c6e5e59fe7fd85c23fb56200d189e"
dependencies = [
 "thiserror-impl",
]

[[package]]
name = "thiserror-impl"
version = "2.0.21"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "fe5197923287db20a58125f0bc85c062f7f2c892de97b18c356f9efb14b28524"
dependencies = [
 "proc-macro2",
 "quote",
 "syn",
]

[[package]]
name = "time"
version = "0.3.55"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "cdb87b95ec50ddfa440816d227a17b2ccbdda963a316a727fda0fc4334f7d134"
dependencies = [
 "deranged",
 "num-conv",
 "powerfmt",
 "serde_core",
 "time-core",
 "time-macros",
]

[[package]]
name = "time-core"
version = "0.1.9"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9e1c906769ad99c88eaa54e728060edef082f8e358ff32030cb7c7d315e81109"

[[package]]
name = "time-macros"
version = "0.2.32"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "7e689342a48d2ea927c87ea50cabf8594854bf940e9310208848d680d668ed85"
dependencies = [
 "num-conv",
 "time-core",
]

[[package]]
name = "tiny-skia"
version = "0.12.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "47ffee5eaaf5527f630fb0e356b90ebdec84d5d18d937c5e440350f88c5a91ea"
dependencies = [
 "arrayref",
 "arrayvec",
 "bytemuck",
 "cfg-if",
 "log",
 "png",
 "tiny-skia-path",
]

[[package]]
name = "tiny-skia-path"
version = "0.12.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "edca365c3faccca67d06593c5980fa6c57687de727a03131735bb85f01fdeeb9"
dependencies = [
 "arrayref",
 "bytemuck",
 "strict-num",
]

[[package]]
name = "tinyvec"
version = "1.13.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "fd3ca314f692efd6c868f8408f53fe444634a845f96c028b97d35f6a1f79f0ee"

[[package]]
name = "toml"
version = "1.2.1+spec-1.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d5755c51863cdac711f1956baf8eb9588e060755f7d3c4c979e70ea1e1f32cd7"
dependencies = [
 "indexmap",
 "serde_core",
 "serde_spanned",
 "toml_datetime",
 "toml_parser",
 "toml_writer",
 "winnow",
]

[[package]]
name = "toml_datetime"
version = "1.1.3+spec-1.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "173f25c883cd2176a2d8212155638c0a60d484a9d84546d270866f40f56b6e49"
dependencies = [
 "serde_core",
]

[[package]]
name = "toml_edit"
version = "0.25.19+spec-1.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "dd43688c4858d7264ae1cf9a9f874a67c3feb74a883b1cd7bebd6a4ea8307218"
dependencies = [
 "indexmap",
 "toml_datetime",
 "toml_parser",
 "toml_writer",
 "winnow",
]

[[package]]
name = "toml_parser"
version = "1.1.5+spec-1.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "baa693a8032d7e1cada7d0041e96126df243179ff061456783ac7f12bda4744c"
dependencies = [
 "winnow",
]

[[package]]
name = "toml_writer"
version = "1.2.0+spec-1.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "009dbb7700f11c55ef83aebbe4c0e9cf1f1ac0844bd8d6f00dc38f302026e13a"

[[package]]
name = "ttf-parser"
version = "0.25.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d2df906b07856748fa3f6e0ad0cbaa047052d4a7dd609e231c4f72cee8c36f31"
dependencies = [
 "core_maths",
]

[[package]]
name = "typenum"
version = "1.20.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b6f5e870be6c3b371b77fe0ee0bafb859fa4964b4404c27de1d380043c4dda20"

[[package]]
name = "unicode-bidi"
version = "0.3.18"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "5c1cb5db39152898a79168971543b1cb5020dff7fe43c8dc468b0885f5e29df5"

[[package]]
name = "unicode-ident"
version = "1.0.27"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a2c754d6c33795a1c324727428e5a7dedb5b06195f9890bdbcba760d3e246563"

[[package]]
name = "unicode-linebreak"
version = "0.1.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3b09c83c3c29d37506a3e260c08c03743a6bb66a9cd432c6934ab501a190571f"

[[package]]
name = "unicode-script"
version = "0.5.9"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "aa04c955db05429d464c74d495c1ee677e1866e783a4c3747f9c0cef7756cabf"

[[package]]
name = "unicode-segmentation"
version = "1.13.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c6f5d3c3b1bf09027a88a6bc961fc00497d651009560b5463668dc81b0fa87a8"

[[package]]
name = "unicode-vo"
version = "0.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b1d386ff53b415b7fe27b50bb44679e2cc4660272694b7b6f3326d8480823a94"

[[package]]
name = "usvg"
version = "0.49.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d09b73ee83641d390ad7ffd9000f347b16eb128e437675b6ff277ea5c7fcf22c"
dependencies = [
 "base64",
 "data-url",
 "fontdb 0.24.0",
 "harfrust 0.12.0",
 "imagesize",
 "kurbo",
 "log",
 "pico-args",
 "roxmltree",
 "simplecss",
 "siphasher",
 "skrifa 0.44.0",
 "strict-num",
 "svgtypes",
 "tiny-skia-path",
 "unicode-bidi",
 "unicode-script",
 "unicode-vo",
 "xmlwriter",
]

[[package]]
name = "version_check"
version = "0.9.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0b928f33d975fc6ad9f86c8f283853ad26bdd5b10b7f1542aa2fa15e2289105a"

[[package]]
name = "vidni-core"
version = "0.1.0"
dependencies = [
 "regex",
 "regress",
 "schemars",
 "serde",
 "serde_json",
 "sha2",
 "toml",
 "toml_edit",
]

[[package]]
name = "vidni-l01-audit"
version = "0.0.0"
dependencies = [
 "serde_json",
 "vidni-core",
 "vidni-media",
]

[[package]]
name = "vidni-media"
version = "0.1.0"
dependencies = [
 "base64",
 "command-fds",
 "cosmic-text",
 "harfrust 0.5.2",
 "hound",
 "libm",
 "png",
 "resvg",
 "serde",
 "serde_json",
 "sha2",
 "syntect",
 "tempfile",
 "ttf-parser",
 "vidni-core",
]

[[package]]
name = "walkdir"
version = "2.5.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "29790946404f91d9c5d06f9874efddea1dc06c5efe94541a7d6863108e3a5e4b"
dependencies = [
 "same-file",
 "winapi-util",
]

[[package]]
name = "winapi-util"
version = "0.1.11"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c2a7b1c03c876122aa43f3020e6c3c3ee5c05081c9a00739faf7503aeba10d22"
dependencies = [
 "windows-sys",
]

[[package]]
name = "windows-link"
version = "0.2.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f0805222e57f7521d6a62e36fa9163bc891acd422f971defe97d64e70d0a4fe5"

[[package]]
name = "windows-sys"
version = "0.61.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ae137229bcbd6cdf0f7b80a31df61766145077ddf49416a728b02cb3921ff3fc"
dependencies = [
 "windows-link",
]

[[package]]
name = "winnow"
version = "1.0.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "8c3b93199df0ab874cdf0c6a94f0a0dc3423fe41f1cafb62b8bd7b1deb277aef"
dependencies = [
 "memchr",
]

[[package]]
name = "xmlwriter"
version = "0.1.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ec7a2a501ed189703dba8b08142f057e887dfc4b2cc4db2d343ac6376ba3e0b9"

[[package]]
name = "yaml-rust"
version = "0.4.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "56c1936c4cc7a1c9ab21a1ebb602eb942ba868cbd44a99cb7cdc5892335e1c85"
dependencies = [
 "linked-hash-map",
]

[[package]]
name = "yazi"
version = "0.2.2"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ac366ea532fa8ee6a992cec9dea525b1dc284e69702f36c2ab5fbebadc81ec86"

[[package]]
name = "zeno"
version = "0.3.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6df3dc4292935e51816d896edcd52aa30bc297907c26167fec31e2b0c6a32524"

[[package]]
name = "zlib-rs"
version = "0.6.8"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "b268e58e7c693d7c271f93ffc4ba3b380412554231c85bf61ca7af91042a4112"

[[package]]
name = "zmij"
version = "1.0.23"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b"
````

</details>

<details><summary>build/native/src/main.rs</summary>

````text
use std::{fs,path::Path};
use vidni_core::{validate,release::Voice,voices,timeline,cues::{self,Record,Records,Interval}};
use vidni_media::build::{self,Setup};
use serde_json::{json,Value};

fn main()->Result<(),String>{
 let mode=std::env::args().nth(1).unwrap_or("dump".into());
 // Second argument: `takes` audits the recorded narration; the default is the draft voice.
 let takes=std::env::args().nth(2).as_deref()==Some("takes");
 let label=if takes {"takes"} else {"draft"};
 let voice=||if takes {Voice::Takes} else {Voice::Draft};
 let dir=Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
 let out=dir.join(if takes {"build/review/recorded-voice"} else {"build/review"});fs::create_dir_all(&out).map_err(|e|e.to_string())?;
 let p=validate::check(&fs::read_to_string(dir.join("vidni.toml")).unwrap(),Some(dir)).map_err(|e|format!("{e:?}"))?;
 let setup=Setup::find(&p,dir)?;let pack=voices::find(&p.voice.draft,voices::store().as_deref())?;
 let overrides:Value=fs::read(if takes {out.join("advisory-overrides.json")} else {dir.join("build/advisory-overrides.json")}).ok().and_then(|b|serde_json::from_slice(&b).ok()).unwrap_or(json!({}));
 let mut cuts=Vec::new();let mut evidence=Vec::new();
 for cut in &p.cuts {
  if mode=="apply" {
   let plan=build::plan_with_review(&p,dir,cut,voice(),pack.as_ref(),&setup,true).map_err(|e|format!("{e:?}"))?;
   let mut records=Records::read(&dir.join(cues::PROPOSALS))?;
   for cue in &plan.emphasis {
    if let Some(v)=overrides.get(&cue.key) {
     if v["audio"].as_str()!=Some(cue.binding.audio.as_str()){return Err(format!("override audio mismatch: {}",cue.key));}
     let interval=Interval{start:(v["start"].as_f64().ok_or("missing start")?*f64::from(cue.binding.rate)).round() as u64,end:((v["end"].as_f64().ok_or("missing end")?*f64::from(cue.binding.rate)).round() as u64).min(cue.binding.samples)};
     interval.check(&cue.binding)?;
     records.entries.insert(cue.key.clone(),Record{binding:cue.binding.clone(),interval});
     evidence.push(json!({"key":cue.key,"binding":cue.binding,"interval":interval,"basis":v,"status":"advisory only; no owner verification"}));
    }
   }
   records.write(&dir.join(cues::PROPOSALS))?;
  }
  let plan=build::plan_with_review(&p,dir,cut,voice(),pack.as_ref(),&setup,true).map_err(|e|format!("{e:?}"))?;
  fs::write(out.join(format!("{}-cues.json",cut.id)),serde_json::to_vec_pretty(&plan.emphasis).unwrap()).unwrap();
  fs::write(out.join(format!("{}-timeline.json",cut.id)),serde_json::to_vec_pretty(plan.timeline()).unwrap()).unwrap();
  let full=dir.join("build/cues/full");fs::create_dir_all(&full).map_err(|e|e.to_string())?;
  fs::write(full.join(format!("{}-{label}.review.en.srt",cut.id)),timeline::srt(plan.timeline())).unwrap();
  fs::write(full.join(format!("{}-{label}.review.en.vtt",cut.id)),timeline::vtt(plan.timeline())).unwrap();
  let mut frames=Vec::new();
  if mode=="frames" || mode=="sample" {
   let mut composer=plan.composer(true)?;
   for cue in plan.emphasis.iter().filter(|_|mode=="frames") {
    let d=cue.display.as_ref().ok_or_else(||format!("unset cue {}",cue.key))?;
    let mut samples=vec![d.start.saturating_sub(1),d.start,(d.start+d.end)/2,d.end-1,d.end];
    for e in cue.events(){samples.push(e.start);samples.push(e.end-1);}
    samples.sort();samples.dedup();
    for frame in samples {
     if frame>=composer.frames(){continue;}
     let image=composer.frame(frame)?;
     if frame==(d.start+d.end)/2 {
      let name=format!("{}-{}-{}.png",cut.id,cue.line_id,cue.key.rsplit('/').next().unwrap());
      image.save_png(&out.join(&name))?;frames.push(json!({"line":cue.line_id,"key":cue.key,"frame":frame,"file":name}));
     }
    }
   }
   for (i,s) in plan.timeline().sentences.iter().enumerate(){
    let frame=(((s.start+s.end)/2.0)*30.0).floor() as u64;
    let name=format!("{}-line-{i:03}.png",cut.id);composer.frame(frame)?.save_png(&out.join(&name))?;
   }
  }
  cuts.push(json!({"cut":cut.id,"duration":plan.timeline().total,"cues":plan.emphasis.len(),"proposed":plan.emphasis.iter().filter(|c|c.interval.is_some()).count(),"verified":plan.emphasis.iter().filter(|c|c.verified).count(),"full_minimum":plan.emphasis.iter().filter(|c|c.display.as_ref().is_some_and(|d|d.end-d.start>=90)).count(),"cutoffs":plan.emphasis.iter().filter_map(|c|c.display.as_ref().filter(|d|d.cutoff.is_some()).map(|d|json!({"key":c.key,"seconds":(d.end-d.start) as f64/30.0,"reason":d.cutoff}))).collect::<Vec<_>>(),"frames":frames}));
 }
 fs::write(out.join(format!("native-{mode}.json")),serde_json::to_vec_pretty(&cuts).unwrap()).unwrap();
 if mode=="apply" {fs::write(out.join("advisory-timing-evidence.json"),serde_json::to_vec_pretty(&evidence).unwrap()).unwrap();}
 println!("{}",serde_json::to_string(&cuts.iter().map(|v|json!({"cut":v["cut"],"duration":v["duration"],"proposed":v["proposed"],"cues":v["cues"],"full_minimum":v["full_minimum"]})).collect::<Vec<_>>()).unwrap());Ok(())
}
````

</details>

<details><summary>build/native/src/bin/l01-geometry.rs</summary>

````text
use serde_json::json;
use std::{fs, path::Path};
use vidni_core::{release::Voice, validate, voices};
use vidni_media::build::{self, Setup};

fn main() -> Result<(), String> {
    let dir = Path::new("examples/nibli-l01-entailment").canonicalize().map_err(|e| e.to_string())?;
    let script = fs::read_to_string(dir.join("vidni.toml")).map_err(|e| e.to_string())?;
    let project = validate::check(&script, Some(&dir)).map_err(|e| format!("{e:?}"))?;
    let setup = Setup::find(&project, &dir)?;
    let pack = voices::find(&project.voice.draft, voices::store().as_deref())?;
    for cut in &project.cuts {
        let plan = build::plan_with_review(&project, &dir, cut, Voice::Draft, pack.as_ref(), &setup, true)
            .map_err(|e| format!("{e:?}"))?;
        let composer = plan.composer(true)?;
        let mut probes = Vec::new();
        for cue in &plan.emphasis {
            let display = cue.display.as_ref().ok_or_else(|| format!("Unset cue {}", cue.key))?;
            for segment in cue.events() {
                let middle = (display.start + display.end) / 2;
                let mut frames = vec![segment.start, segment.end - 1];
                if segment.end == composer.frames() && segment.end - segment.start > 1 {
                    frames.push(segment.end - 2);
                }
                if (segment.start..segment.end).contains(&middle) {
                    frames.push(middle);
                }
                frames.sort_unstable();
                frames.dedup();
                for frame in frames {
                    probes.push(json!({
                        "key": cue.key, "frame": frame, "phrase": cue.phrase,
                        "midpoint": frame == middle,
                        "boxes": composer.emphasis_boxes(segment, frame)?,
                    }));
                }
            }
        }
        let dest = dir.join(format!("build/review/{}-output-boxes.json", cut.id));
        fs::write(dest, serde_json::to_vec_pretty(&probes).unwrap()).map_err(|e| e.to_string())?;
        println!("{}: {} output-frame measurements", cut.id, probes.len());
    }
    Ok(())
}
````

</details>

<details><summary>build/review/check_encoded.py</summary>

````text
"""Check the actual encoded audio and measured outlines in one synthetic review cut."""

import json
import math
import subprocess
import sys
import wave
from collections import defaultdict
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.signal import correlate, resample_poly


review = Path(__file__).resolve().parent
project = review.parents[1]
cut = sys.argv[1]
video = project / f"build/cues/full/{cut}-draft.review.mp4"
receipt = json.loads(video.with_suffix(".json").read_bytes())
timeline = json.loads((review / f"{cut}-timeline.json").read_bytes())
evidence = review / "independent"
evidence.mkdir(exist_ok=True)
rate = 16_000


def inspect_audio():
    audio = subprocess.check_output(["ffmpeg", "-v", "error", "-i", str(video), "-map", "0:a:0",
                                     "-ar", str(rate), "-ac", "1", "-f", "s16le", "-"])
    master = np.frombuffer(audio, dtype="<i2").astype(np.float32)
    # Keep the extracted audio long enough to run a second transcription of the mux.
    with wave.open(str(evidence / f"{cut}-decoded.wav"), "wb") as out:
        out.setparams((1, 2, rate, 0, "NONE", "not compressed"))
        out.writeframes(audio)
    by_line = defaultdict(list)
    for cue in receipt["emphasis"]:
        by_line[cue["line"]].append(cue)
    rows = []
    for line in timeline["sentences"]:
        with wave.open(str(project / line["wav"])) as kept:
            source_rate = kept.getframerate()
            assert kept.getnchannels() == 1
            pcm = np.frombuffer(kept.readframes(kept.getnframes()), dtype="<i2").astype(np.float32)
        factor = math.gcd(rate, source_rate)
        reference = resample_poly(pcm, rate // factor, source_rate // factor)
        anchor = round(line["start"] * rate)
        pieces = [(Path(line["wav"]).parent.name, 0, len(reference))]
        for cue in by_line[line["k"]]:
            interval = cue["interval"]
            pieces.append((cue["key"], round(interval["start"] * rate / source_rate), round(interval["end"] * rate / source_rate)))
        for name, start, end in pieces:
            phrase = reference[start:end]
            phrase = phrase - phrase.mean()
            expected = anchor + start
            lo = max(0, expected - rate // 5)
            window = master[lo:expected + len(phrase) + rate // 5]
            xc = correlate(window, phrase, mode="valid", method="fft")
            energy = np.concatenate(([0.0], np.cumsum(window.astype(np.float64) ** 2)))
            norm = np.sqrt(np.maximum(energy[len(phrase):] - energy[:-len(phrase)], 1) * np.dot(phrase, phrase))
            scores = xc / norm
            position = int(scores.argmax())
            rows.append({"name": name, "offset_ms": (lo + position - expected) * 1000 / rate,
                         "correlation": round(float(scores[position]), 5)})
    return rows


def inspect_frames():
    probes = json.loads((review / f"{cut}-output-boxes.json").read_bytes())
    frames = int(subprocess.check_output(["ffprobe", "-v", "error", "-select_streams", "v:0",
                 "-show_entries", "stream=nb_frames", "-of", "csv=p=0", str(video)]).strip())
    width, height = receipt["size"]
    by_frame = defaultdict(list)
    for item in probes:
        if item["frame"] < frames:
            by_frame[item["frame"]].append(item)
    for cue in receipt["emphasis"]:
        edges = {item["frame"] for item in probes if item["key"] == cue["key"]}
        assert cue["display"]["start"] in edges and min(cue["display"]["end"], frames)-1 in edges
    selected = sorted(by_frame)
    terms = [f"eq(n,{n})" for n in selected]
    while len(terms) > 1:
        terms = [f"({terms[i]}+{terms[i+1]})" if i+1 < len(terms) else terms[i]
                 for i in range(0, len(terms), 2)]
    expr = terms[0]
    args = ["ffmpeg", "-nostdin", "-v", "error", "-threads", "4", "-i", str(video), "-map", "0:v:0",
            "-vf", f"select='{expr}'", "-fps_mode", "passthrough", "-pix_fmt", "rgb24", "-f", "rawvideo", "-"]
    rows, tiles = [], []
    font_file = subprocess.check_output(["fc-match", "-f", "%{file}", "IBM Plex Sans"], text=True).strip()
    font = ImageFont.truetype(font_file, 16)
    with subprocess.Popen(args, stdout=subprocess.PIPE) as proc:
        for n in selected:
            data = proc.stdout.read(width * height * 3)
            assert len(data) == width * height * 3, (n, "short decoded frame")
            rgb = np.frombuffer(data, dtype=np.uint8).reshape(height, width, 3)
            for item in by_frame[n]:
                outlines = []
                bounds = []
                for x, y, w, h in item["boxes"]:
                    l, t = math.floor(x), math.floor(y)
                    r, b = math.ceil(x + w), math.ceil(y + h)
                    bounds.append((l, t, r, b))
                    # Use the centre of each 3-pixel QUINE stroke, away from corners.
                    sides = [rgb[t, l+3:r-2], rgb[b, l+3:r-2], rgb[t+2:b-1, l+1], rgb[t+2:b-1, r-1]]
                    fractions = []
                    for side in sides:
                        red, green, blue = side.astype(np.int16).T
                        fractions.append(float(np.mean((red > 165) & (red-green > 75) & (green < 155) & (blue < 125))))
                    outlines.append(round(min(fractions), 3))
                rows.append({"key": item["key"], "frame": n, "weakest_edge_fraction": min(outlines)})
                if item["midpoint"]:
                    l = min(b[0] for b in bounds); t = min(b[1] for b in bounds)
                    r = max(b[2] for b in bounds); b = max(z[3] for z in bounds)
                    rect = (max(0,l-85), max(0,t-32), min(width,r+85), min(height,b+32))
                    crop = Image.fromarray(rgb).crop(rect)
                    crop.thumbnail((556, 121))
                    tile = Image.new("RGB", (572, 156), (27,28,32))
                    tile.paste(crop, ((572-crop.width)//2, (121-crop.height)//2))
                    label = f"{n/30:6.2f}s   {item['phrase']}"
                    ImageDraw.Draw(tile).text((8,129), label, font=font, fill="white")
                    tiles.append(tile)
        assert proc.stdout.read(1) == b"" and proc.wait() == 0
    for i in range(0, len(tiles), 16):
        group = tiles[i:i+16]
        sheet = Image.new("RGB", (1148, 160 * math.ceil(len(group)/2)), (10,10,14))
        for j, tile in enumerate(group):
            sheet.paste(tile, ((j%2)*576, (j//2)*160))
        sheet.save(evidence / f"{cut}-outlines-{i//16+1:02}.jpg", quality=91)
    assert len(tiles) == len(receipt["emphasis"])
    return rows


audio_checks = inspect_audio()
frame_checks = inspect_frames()
report = {"video_sha256": receipt["sha256"], "audio": audio_checks, "frames": frame_checks}
(evidence / f"{cut}-encoded.json").write_text(json.dumps(report, indent=2) + "\n")
bad_audio = [r for r in audio_checks if abs(r["offset_ms"]) > 1000/30 or r["correlation"] < .8]
bad_frames = [r for r in frame_checks if r["weakest_edge_fraction"] < .87]
print(cut, len(audio_checks), "waveform matches,", len(frame_checks), "outline probes;",
      "audio exceptions", bad_audio, "visual exceptions", bad_frames, flush=True)
if bad_audio or bad_frames:
    raise SystemExit(1)
````

</details>

<details><summary>build/review/independent/compare.py</summary>

````text
"""Compare each highlight's spoken interval with whisper's DTW word times
taken from the review video's own audio."""
import json, re, sys, difflib

receipt, asr = sys.argv[1], sys.argv[2]
d = json.load(open(receipt))
fps = d['fps']
a = json.load(open(asr))

# Words from tokens: a token beginning with a space starts a word.
words = []
for seg in a['transcription']:
    for t in seg['tokens']:
        txt = t['text']
        if txt.startswith('[_') or t['t_dtw'] < 0:
            continue
        if txt.startswith(' ') or not words:
            words.append({'w': txt.strip(), 't': t['t_dtw'] / 100})
        else:
            words[-1]['w'] += txt
for w in words:
    w['n'] = re.sub(r"[^a-z0-9$&']", '', w['w'].lower())
words = [w for w in words if w['n']]
for i, w in enumerate(words):
    w['end'] = words[i + 1]['t'] if i + 1 < len(words) else w['t'] + 0.4

def norm(s):
    return [re.sub(r"[^a-z0-9$&']", '', x.lower()) for x in s.replace('-', ' ').split()]

rows = []
for e in d['emphasis']:
    s = e['line_start'] + e['interval']['start'] / e['binding']['rate']
    t = e['line_start'] + e['interval']['end'] / e['binding']['rate']
    ph = [x for x in norm(e['phrase']) if x]
    joined = ''.join(ph)
    best = None
    # Candidate windows of whisper words within 4 s of the cue.
    near = [i for i, w in enumerate(words) if s - 4 <= w['t'] <= t + 4]
    for i in near:
        for n in range(1, len(ph) + 3):
            if i + n > len(words):
                break
            cand = ''.join(w['n'] for w in words[i:i + n])
            r = difflib.SequenceMatcher(None, joined, cand).ratio()
            dist = abs(words[i]['t'] - s)
            score = r - 0.05 * dist
            if best is None or score > best[0]:
                best = (score, r, i, n)
    _, r, i, n = best
    w0, w1 = words[i], words[i + n - 1]
    heard = ' '.join(w['w'] for w in words[i:i + n])
    ctx = ' '.join(w['w'] for w in words[max(0, i - 3):i + n + 3])
    rows.append((e, s, t, r, w0['t'], w1['end'], heard, ctx))

for e, s, t, r, ws, we, heard, ctx in rows:
    ds = s - ws
    de = t - we
    m = int(s // 60)
    flag = ''
    if r < 0.75:
        flag += ' LOWMATCH'
    if abs(ds) > 0.35:
        flag += ' START?'
    print(f"{m}:{s % 60:05.2f} {e['key'].split('/')[-2]:<24}{e['key'].split('/')[-1]:<8} "
          f"'{e['phrase']}' heard='{heard}' r={r:.2f} start-dtw={ds:+.2f} end-dtw={de:+.2f}{flag}")
    if flag:
        print(f"      context: {ctx}")
````

</details>
