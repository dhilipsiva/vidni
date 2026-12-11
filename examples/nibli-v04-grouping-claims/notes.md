# And, Or and Not at the Parcel Shop

**Neuro-Symbolic Lesson 6 · V04**

The clerk at the familiar parcel counter is closing a new dispatch note. The shop’s invented paperwork policy requires a shipping label and at least one receipt. Each statement is about an entry on this note. A second note listing only the digital receipt reveals exactly where the two readings part.

## Narration and storyboard

<a id="v04-dispatch"></a>
### The dispatch note

Back at the shop, another parcel is ready to go on the van. The clerk has one last piece of paperwork to close.

The dispatch note lists what the clerk has checked for this parcel. Two entries are on it so far.

One is the shipping label, and the other is a digital receipt. The customer asked for a copy by email.

The shop's checklist requires a shipping label every time. The clerk also needs an entry for a receipt.

The receipt can be paper or digital. If the customer takes a paper copy as well as the email, the paperwork still qualifies.

Where the choice begins makes a difference. In Neuro-Symbolic Lesson 6, we'll put that choice into a claim the clerk can check.

| Recording line | Scene | Measured emphasis |
|---|---|---|
| v04-dispatch-01 | counter | “another parcel” → parcel |
| v04-dispatch-02 | counter | “dispatch note” → note |
| v04-dispatch-03 | counter | “shipping label” → label · “digital receipt” → digital |
| v04-dispatch-04 | policy | “a shipping label” → label |
| v04-dispatch-05 | policy | “paper or digital” → choice |
| v04-dispatch-06 | policy | “Where the choice begins” → goal |

<a id="v04-entries"></a>
### From an entry to a claim

The clerk enters the shipping label on one line and the digital receipt on the next. Here are those two records in the playground.

The word member is the predicate name. It expresses a relationship we already know from the shop's lists.

The first place names the entry. The second place names the list it belongs to. Here that list is the dispatch note.

The shipping label is listed. This whole line records the clerk's observation for one parcel.

A paper receipt is listed, or a digital receipt is listed. Each side can now be checked against the same note.

The vertical bar joins those two whole claims. We can read it out loud as the word or.

The claim comes back true. The digital entry supplies one of the two ways to satisfy it, even with no paper entry.

Inclusive or also allows both receipts. After adding a paper copy on a separate example note, the same claim still comes back true.

| Recording line | Scene | Measured emphasis |
|---|---|---|
| v04-entries-01 | entries | “shipping label” → rawlabel · “digital receipt” → rawdigital |
| v04-entries-02 | syntax | “word member” → pred |
| v04-entries-03 | syntax | “first place” → first · “second place” → second |
| v04-entries-04 | syntax | “The shipping label is listed” → read |
| v04-entries-05 | or-claim | “paper receipt” → left · “digital receipt” → right |
| v04-entries-06 | or-claim | “vertical bar” → bar |
| v04-entries-07 | or-claim | “comes back true” → verdict |
| v04-entries-08 | or-both | “both receipts” → both |

<a id="v04-grouping"></a>
### Two readings of the checklist

The top word on the left is and. As in the shop's earlier parcel rule, both branches underneath it have to hold.

One branch requires the label. The other branch gives the clerk a choice between the two receipts.

The parentheses enclose the choice. Either path through those parentheses still leaves a shipping label to account for.

The top word on the right is or. That single change gives the digital receipt a different job.

The label and paper receipt form one branch together. The digital branch stands on its own, all the way up to the top.

With a label and a digital receipt listed, both readings pass. These are the two verdicts from the playground for that note.

In the full claim, the ampersand joins the shipping label to the pair of receipt claims inside the parentheses.

There are two closing parentheses at the end. The first closes the last membership claim. The second closes the choice between receipts.

| Recording line | Scene | Measured emphasis |
|---|---|---|
| v04-grouping-01 | trees-full | “top word on the left” → ltop |
| v04-grouping-02 | trees-full | “One branch” → llabel · “other branch” → lchoice |
| v04-grouping-03 | trees-full | “parentheses enclose the choice” → lparen |
| v04-grouping-04 | trees-full | “top word on the right” → rtop |
| v04-grouping-05 | trees-full | “label and paper” → rpair · “digital branch” → rdigital |
| v04-grouping-06 | trees-full | “both readings pass” → lbadge · “both readings pass” → rbadge |
| v04-grouping-07 | full-kr | “ampersand” → amp |
| v04-grouping-08 | full-kr | “two closing parentheses” → closers · “The first closes” → inner · “The second closes” → outer |

<a id="v04-missing"></a>
### The digital receipt by itself

A second dispatch note lists only the digital receipt. The missing entry that matters to the clerk is the shipping label.

The receipt branch succeeds on the left. Its parent still requires the separate label branch, and the note has nothing to supply there.

The playground returns false for the checklist. The clerk keeps the paperwork open until the label is on the note.

On the right, the digital branch goes straight to or. Once that branch succeeds, the pair on the other side can fail.

The playground returns true for this reading. It has evaluated the parentheses exactly as written, even though the shop requires a label.

| Recording line | Scene | Measured emphasis |
|---|---|---|
| v04-missing-01 | trees-only | “only the digital receipt” → note |
| v04-missing-02 | trees-only | “receipt branch succeeds” → lchoice |
| v04-missing-03 | trees-only | “false for the checklist” → lbadge |
| v04-missing-04 | trees-only | “digital branch” → rdigital |
| v04-missing-05 | trees-only | “true for this reading” → rbadge |

<a id="v04-rows"></a>
### Where the readings disagree

A truth table lays out the possible entries. Each row describes one note, and the last two columns show what the readings say about it.

These four rows cover the notes without a label. The checklist fails on every row because it always requires that entry.

With no digital receipt either, the other reading fails too. A paper receipt alone still needs a label on its branch.

Where a digital receipt is listed, the other reading passes. That happens once with paper absent and once with paper present.

Those two rows are the only disagreements out of eight. When a label is present, either reading just needs at least one receipt.

Without parentheses, Nibli groups and more tightly than or. It pairs the label with the paper receipt before considering the digital entry.

Writing the parentheses around the receipts makes the intended requirement visible, even to someone who has never seen that ordering rule.

| Recording line | Scene | Measured emphasis |
|---|---|---|
| v04-rows-01 | table | “truth table” → headers |
| v04-rows-02 | table | “without a label” → empty |
| v04-rows-03 | table | “no digital receipt” → off |
| v04-rows-04 | table | “digital receipt is listed” → differ |
| v04-rows-05 | table | “two rows” → count |
| v04-rows-06 | precedence | “Without parentheses” → and |
| v04-rows-07 | precedence | “parentheses around the receipts” → correct |

<a id="v04-operators"></a>
### Exactly one, both or neither

Sometimes a clerk really does mean exactly one receipt. The little caret spells exclusive or. A second receipt changes the answer.

With just the digital receipt, exclusive or is true. With both receipts listed, exclusive or turns false. Inclusive or stays true in both cases.

The last column reads if and only if. It compares the answers to the two receipt claims. They have to agree.

When both receipts are listed, the answers agree. They also agree if both entries are absent. A single receipt makes them different.

| Recording line | Scene | Measured emphasis |
|---|---|---|
| v04-operators-01 | operators | “exactly one” → xor |
| v04-operators-02 | operators | “just the digital receipt” → xor-one · “both receipts listed” → xor-two |
| v04-operators-03 | operators | “if and only if” → iff |
| v04-operators-04 | operators | “both receipts are listed” → iff-both · “both entries are absent” → iff-none |

<a id="v04-absence"></a>
### What the missing paper entry supports

The wavy mark before the paper receipt claim means not. It applies to that one claim about this note.

The verdict is true. The inner search for a paper receipt comes back false, so the negated claim succeeds on this note.

The playground calls this the closed-world assumption. The answer depends on the records available when the clerk runs the check.

A paper receipt might still be on the counter. To establish that someone checked the counter and found none, the clerk would need a record of that check.

| Recording line | Scene | Measured emphasis |
|---|---|---|
| v04-absence-01 | absence | “wavy mark” → tilde |
| v04-absence-02 | absence | “verdict is true” → badge |
| v04-absence-03 | absence | “closed-world assumption” → closed |
| v04-absence-04 | absence | “paper receipt might” → paper |

<a id="v04-premise"></a>
### What the clerk can record

Suppose the clerk hears only that a receipt exists, paper or digital, and enters that alternative as a premise in a fresh knowledge base.

The playground calls this a bare disjunction. It refuses to store the alternative because neither individual receipt was established.

The status shows zero assertions. A truth table tells us when a claim would pass. The engine also has a rule about what it can store.

The clerk can see the digital copy in the email record. That gives the clerk a specific entry to put on the note.

Evaluating the alternative now returns true. The recorded digital receipt supports it, and the paper receipt can remain unconfirmed.

| Recording line | Scene | Measured emphasis |
|---|---|---|
| v04-premise-01 | refusal | “paper or digital” → input |
| v04-premise-02 | refusal | “bare disjunction” → refused |
| v04-premise-03 | refusal | “zero assertions” → zero |
| v04-premise-04 | repair | “digital copy” → fact |
| v04-premise-05 | repair | “Evaluating the alternative” → verdict |

<a id="v04-pickup"></a>
### A pickup notice at the same counter

The same shop sends pickup notices by text or by email. Either way, the clerk needs the shelf number so staff can find the parcel.

Put the shelf number after the choice, joined by and. The parentheses now come first, while the mandatory entry comes last.

The text entry alone would pass a reading that paired the shelf number only with email. The intended checklist still calls for a shelf.

Add the shelf number to that text notice, and the intended claim passes. It would pass for an email with a shelf number too.

The clerk decides which entries belong together. The parentheses carry that decision into the claim the engine evaluates.

Next we'll look at what follows from a set of records, and how one possible counterexample can settle the issue.

| Recording line | Scene | Measured emphasis |
|---|---|---|
| v04-pickup-01 | pickup | “text or by email” → options |
| v04-pickup-02 | pickup | “shelf number after the choice” → shelf |
| v04-pickup-03 | pickup | “text entry alone” → wrong |
| v04-pickup-04 | pickup-complete | “Add the shelf number” → badge |
| v04-pickup-05 | pickup-complete | “which entries belong together” → group |
| v04-pickup-06 | pickup-complete | “what follows” → next |

<a id="v04-short-story"></a>
### Standalone Short · The Missing Shipping Label

A digital receipt is the only entry on a parcel shop's dispatch note. The clerk still needs a shipping label to close the paperwork.

The receipt can be paper or digital. Those are the two alternatives the shop accepts, and either one can go alongside the label.

The first reading puts the label and the paper receipt together, then says or digital. A digital receipt can take that last branch all by itself.

That reading passes with the label missing. The clerk moves the parentheses to put just the two receipts together.

The second reading requires a shipping label and either receipt. The digital entry settles the receipt part of the checklist.

The missing label still makes the whole claim false. Now the check keeps this parcel's paperwork open until its label is listed.

| Recording line | Scene | Measured emphasis |
|---|---|---|
| v04-short-story-01 | short-note | “digital receipt” → digital |
| v04-short-story-02 | short-note | “paper or digital” → choice |
| v04-short-story-03 | short-compare | “first reading” → wrong · “last branch” → outside |
| v04-short-story-04 | short-compare | “reading passes” → wpass · “two receipts together” → right |
| v04-short-story-05 | short-compare | “shipping label” → required · “receipt part” → right |
| v04-short-story-06 | short-compare | “whole claim false” → rfail |

## Language and evidence

The predicate `member(entry, list)` expresses membership. Each of Label, Paper and Digital in the diagrams abbreviates a whole claim about the same dispatch note. The parentheses join those claims. In the executable lines the list is `DispatchNote` and the entry names are `ShippingLabel`, `PaperReceipt` and `DigitalReceipt`. The pickup variation uses `TextNotice`, `EmailNotice` and `ShelfNumber` on `PickupNote`. A handwritten or emailed receipt can coexist with its other copy.

| Intended checklist | Other grouping | Without parentheses |
|---|---|---|
| `L & (P OR D)` | `(L & P) OR D` | AND binds before OR, giving the second grouping. |

The diagrams spell the connectives in words. In KR, AND is `&`, inclusive OR is `|`, exclusive OR is `^` and equivalence is `<->`. Unary `~` applies to the following single predication in this lesson. The host puts `? ` before a line to evaluate it. The playground has a separate field for that operation.

The public language contract specifies grouping, precedence and operators. The committed lexicon defines the predicate and its two places. The reasoner implements the admission rule for bare disjunctions. The unit of evidence in this lesson is a recorded entry. The clerk's knowledge base contains positive observations. A missing paper entry can support a negated claim under the engine's closed-world reading. Determining whether a paper receipt is on the counter takes a separate observation. [Language contract, sections 6 and 14](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/NIBLI_KR.md) · [Predicate vocabulary](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/nibli-lexicon/src/corpus/predicates.rs) · [Premise admission](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/nibli-reason/src/kb.rs)

**Coverage.** CH04.01 and CH07.01 are taught in the entry, inclusive OR, grouping and negation scenes. APP-A.01 covers the four binary operators on whole claims. APP-D.03 covers their spellings and the precedence example. The course glossary and the full precedence order remain reference material. The pickup notice supplies a second use with the mandatory item last. The optional companion activity is `found.connectives-scope`.

### Playground reference

For the first dispatch note, enter these two facts in the knowledge base.

```text
member(ShippingLabel, DispatchNote).
member(DigitalReceipt, DispatchNote).
```

Review the encoding. Evaluate these one at a time in the separate claim field.

```text
member(ShippingLabel, DispatchNote) & (member(PaperReceipt, DispatchNote) | member(DigitalReceipt, DispatchNote)).
(member(ShippingLabel, DispatchNote) & member(PaperReceipt, DispatchNote)) | member(DigitalReceipt, DispatchNote).
```

Both give TRUE. For the second dispatch note, keep only the digital entry in a fresh knowledge base and review that encoding. The first claim gives FALSE and the second gives TRUE. The [digital-only transcript](../../../nibli/book/editorial/youtube-course/fixtures/V04/parcel-row-001.off.txt) also shows the unparenthesized form and all the receipt operators.

The language orders its operators from tightest to loosest as `~`, deontic or tense prefixes, `&`, `|`, `^`, `<->`, then `->`. The last associates to the right. This lesson uses explicit parentheses whenever the position of the choice matters.

**Production evidence.** The ten parcel sessions have expectations saved before execution and both materialization profiles. The original engineering fixtures are the historical V04 case. For the table, label absent and digital present are the only two disagreements, once for each value of paper. [Dispatch fixtures and transcripts](../../../nibli/book/editorial/youtube-course/fixtures/V04/parcel-notes.md)

The bundled playground was replayed in Chromium. Each embedded excerpt contains the original PNG bytes. Its text and verdict bounds come from the DOM of that capture; the camera frames the relevant region. The absence shot shows the playground’s own closed-world explanation, the refusal has its own pane, and the paired badges are the actual evaluated results. [Browser replay and raw captures](build/playground/receipt.json)

<a id="synthetic-review"></a>
## Synthetic review delivery · 2026-11-21

| Cut | Runtime | Video | Captions |
|---|---|---|---|
| Main · Neuro-Symbolic Lesson 6 | 6:57.816 | [Watch the main](build/cues/full/long-draft.review.mp4) | [SRT](build/cues/full/long-draft.review.en.srt) · [VTT](build/cues/full/long-draft.review.en.vtt) |
| Vertical Short · The Missing Shipping Label | 0:50.200 | [Watch the Short](build/cues/full/short-draft.review.mp4) | [SRT](build/cues/full/short-draft.review.en.srt) · [VTT](build/cues/full/short-draft.review.en.vtt) |

Both use the synthetic Piper voice and Vidni’s visible review label. The main has 9 timed chapters, 118 captions and 64 highlights. The Short has 13 captions and 9 highlights. Both use H.264 at 30 fps and AAC stereo at 48 kHz. Their measured integrated loudness is -14.10 and -14.18 LUFS respectively. [Media measurements](build/review/media-checks.json)

```text
00:00 The dispatch note
00:44 From an entry to a claim
01:43 Two readings of the checklist
02:42 The digital receipt by itself
03:22 Where the readings disagree
04:19 Exactly one, both or neither
04:56 What the missing paper entry supports
05:26 What the clerk can record
06:08 A pickup notice at the same counter
```

All 73 outlines hold for at least three seconds without a scene or camera cutoff. Each bound phrase was aligned to its own clip with the pinned local word-timing model. Both review files were decoded, yielding 132 waveform comparisons of narration lines and cued phrases, and 225 checks on the outline edges at their measured screen positions. A separate transcription of the muxed audio matched every highlighted phrase. Highlight starts ranged from 0.03 to 0.23 seconds before the recognizer’s first token centre. For 12 cues the initial proposal fell in a quiet interval, so the start was moved to the measured return of speech. The speech check heard all 59 lines as scripted. The course manuscript screen found zero shared 12-word and zero qualifying 6-word windows. [Main waveform and frame checks](build/review/independent/long-encoded.json) · [Short checks](build/review/independent/short-encoded.json) · [Main phrase timing](build/review/independent/long-timing.txt) · [Short phrase timing](build/review/independent/short-timing.txt) · [Speech](build/hear.log) · [Originality](build/narration-originality.log)

The parcel fixtures passed 132 checks over 10 fresh sessions on both materialization profiles. The bundled playground passed 17 checks across 18 captured states. Its closed-world explanation includes the inner search returning FALSE. The narration explains how that supports the negated claim returning TRUE. The premise refusal frames the original wording and the status showing zero assertions. [Fixture evidence](../../../nibli/book/editorial/youtube-course/fixtures/V04/parcel-notes.md) · [Browser evidence](build/playground/receipt.json)

| Cut | SHA-256 of this review |
|---|---|
| Main | `ee22c63c2d0fc5dae5ff03192ad6e04cdb2e223841f96d89ea87c1aa9e7635f9` |
| Short | `6d470e636e92ebac9f520b428b4b427ddaaf16449b2a945f06b8c03ebc6b5f5e` |

### Recording handoff

The creator reviews these two files, ratifies the script and records the 59 lines. Run from the Vidni repository.

```sh
./target/release/vidni ratify examples/nibli-v04-grouping-claims
./target/release/vidni record examples/nibli-v04-grouping-claims
```

The kept recordings receive fresh highlight alignment and a new pair of review files. After the creator confirms those cuts, the delivery includes a main master, captioned main, vertical Short, measured chapters and the complete YouTube and social sharing copy, with `[YouTube link]` until the Lesson 6 URL is supplied.

<a id="recorded-final"></a>
## Recorded-voice final delivery

The creator reported publishing the main lesson on YouTube. [Watch the published main lesson in the course playlist](https://www.youtube.com/watch?v=UGRi9cXxcMs&list=PLAQKTXMK9CyY)

| Cut | Runtime | Video |
|---|---|---|
| Main master | 6:58.625 | [Main MP4](out/long.mp4) |
| Main with captions on screen | 6:58.625 | [Captioned main](out/long.captioned.mp4) |
| Vertical Short · The Missing Shipping Label | 0:50.489 | [Short MP4](out/short.mp4) |

The creator approved both recorded reviews. Vidni recorded confirmation for all 73 cues against the exact reviewed MP4s. The main’s final closing-parenthesis cue holds for 2.8 seconds before the scene removes its target. Every other cue holds for at least three seconds.

All three exports decoded fully. The sidecar captions match the recorded reviews, and the chapter list matches the main master’s embedded chapters. [Main English captions](out/long.en.srt) · [Short English captions](out/short.en.srt) · [Chapters](out/long.chapters.txt) · [Publishing and sharing copy](out/publishing-copy.txt)

<details><summary>Publishing and sharing copy</summary>

```text
Neuro-Symbolic Lesson 6 · And, Or and Not at the Parcel Shop
Main 6:58.625 · Short 0:50.489

Full lesson on YouTube
https://www.youtube.com/watch?v=UGRi9cXxcMs&list=PLAQKTXMK9CyY

Main YouTube title

And, Or and Not at the Parcel Shop | Neuro-Symbolic Lesson 6

Main YouTube description

The parcel shop requires a shipping label and either a paper or a digital receipt. One dispatch note lists the label and a digital receipt. Both readings of the checklist pass. On a second note, the digital receipt is the only entry. One reading still passes, while the shop’s intended checklist returns FALSE.

Follow the two readings in Nibli KR to see how parentheses change which claims have to hold. We use a truth table to find where the readings disagree, then compare inclusive OR, exclusive OR, and “if and only if.” We also evaluate a claim about the missing paper receipt and see why Nibli can evaluate a bare OR while refusing to store it as a premise.

Chapters
0:00 The dispatch note
0:40 From an entry to a claim
1:40 Two readings of the checklist
2:38 The digital receipt by itself
3:17 Where the readings disagree
4:16 Exactly one, both or neither
4:54 What the missing paper entry supports
5:27 What the clerk can record
6:08 A pickup notice at the same counter

Try the claims in the Nibli playground
https://dhilipsiva.dev/nibli-playground/

Previous lesson · The Place You Leave Empty
https://www.youtube.com/watch?v=VB4imPiXErs&list=PLAQKTXMK9CyY&index=1

YouTube Short title

The Missing Shipping Label | Neuro-Symbolic Lesson 6

YouTube Short description

A digital receipt is the only entry on the dispatch note. One reading passes with the shipping label missing. Move the parentheses around the two receipt choices, and the label becomes required in both cases.

The full lesson traces both verdicts and shows how to write the checklist in Nibli KR.
https://www.youtube.com/watch?v=UGRi9cXxcMs&list=PLAQKTXMK9CyY

#Shorts #SymbolicReasoning

LinkedIn link post

I used a parcel shop checklist to show how a requirement can change when you move the parentheses.

The clerk needs a shipping label and either kind of receipt. But if you group the label with the paper receipt, the digital receipt can satisfy the claim on its own.

In Neuro-Symbolic Lesson 6, I evaluate both readings in the Nibli playground and use a truth table to show exactly where they disagree.
https://www.youtube.com/watch?v=UGRi9cXxcMs&list=PLAQKTXMK9CyY

Facebook link post

Our fictional parcel shop has a digital receipt for a parcel, but the shipping label is missing. One reading of the dispatch checklist still passes.

In Lesson 6, I walk through both readings and show how grouping the receipt choices keeps the label required.
https://www.youtube.com/watch?v=UGRi9cXxcMs&list=PLAQKTXMK9CyY

X.com link post

A digital receipt is on the dispatch note. The shipping label is missing. One reading of the checklist passes anyway. In Neuro-Symbolic Lesson 6, I show how moving the parentheses changes the claim. https://www.youtube.com/watch?v=UGRi9cXxcMs&list=PLAQKTXMK9CyY

Threads link post

Put the label and paper receipt together, and a digital receipt can take the other branch all by itself.

Put the two receipts together, and either one satisfies the receipt requirement. The label still has to be on the note.

I walk through both results in the Nibli playground.
https://www.youtube.com/watch?v=UGRi9cXxcMs&list=PLAQKTXMK9CyY

Instagram link post

One dispatch note. Two ways to read the checklist.

The first reading passes with just a digital receipt. Group the receipt choices together and the missing shipping label changes the verdict.

And, Or and Not at the Parcel Shop · Neuro-Symbolic Lesson 6
https://www.youtube.com/watch?v=UGRi9cXxcMs&list=PLAQKTXMK9CyY

#SymbolicReasoning #KnowledgeRepresentation

WhatsApp Status caption

The shipping label is missing, but one version of the checklist still passes. See what changes when the parentheses move.
https://www.youtube.com/watch?v=UGRi9cXxcMs&list=PLAQKTXMK9CyY

Instagram Reels caption

Same dispatch note, different verdict. Move the parentheses around the receipt choices and the shipping label stays required.
https://www.youtube.com/watch?v=UGRi9cXxcMs&list=PLAQKTXMK9CyY

#SymbolicReasoning
```

</details>

<a id="production-recipes"></a>
## Reproducing the review

Vidni keeps generated assets under `build/`. The sources below restore the artwork, genuine browser captures and review checks if that directory is regenerated. To restore a block, save its contents to the path in its summary. The TOML above the build directory is the editable script. Regenerate it from the archived storyboard only when reproducing this initial version.

Run these from the Vidni repository inside its pinned Nix shell. The fixture runner uses the existing course host and component. The browser capture uses the bundled playground checked out beside Vidni. The Python media check uses NumPy, SciPy and Pillow.

```sh
export VIDNI_ASSISTANT=1 VIDNI_VOICES="$VIDNI_PINNED_VOICES"
project=examples/nibli-v04-grouping-claims
python3 "$project/build/run_fixtures.py"
node "$project/build/capture_playground.mjs"
python3 "$project/build/art.py"
./target/release/vidni validate "$project"
cargo build --offline --manifest-path "$project/build/native/Cargo.toml" --target-dir target
for stage in art propose dump align apply preview geometry media verify-short verify-long hear; do
    bash "$project/build/produce.sh" "$stage" || break
done
```

<details><summary>build/story.tsv</summary>

````text
# dispatch	The dispatch note
counter	parcel=another parcel	Back at the shop, another parcel is ready to go on the van. The clerk has one last piece of paperwork to close.
counter	note=dispatch note	The dispatch note lists what the clerk has checked for this parcel. Two entries are on it so far.
counter	label=shipping label;;digital=digital receipt	One is the shipping label, and the other is a digital receipt. The customer asked for a copy by email.
policy	label=a shipping label	The shop's checklist requires a shipping label every time. The clerk also needs an entry for a receipt.
policy	choice=paper or digital	The receipt can be paper or digital. If the customer takes a paper copy as well as the email, the paperwork still qualifies.
policy	goal=where the choice begins	Where the choice begins makes a difference. In Neuro-Symbolic Lesson 6, we'll put that choice into a claim the clerk can check.
# entries	From an entry to a claim
entries	rawlabel=shipping label;;rawdigital=digital receipt	The clerk enters the shipping label on one line and the digital receipt on the next. Here are those two records in the playground.
syntax	pred=word member	The word member is the predicate name. It expresses a relationship we already know from the shop's lists.
syntax	first=first place;;second=second place	The first place names the entry. The second place names the list it belongs to. Here that list is the dispatch note.
syntax	read=the shipping label is listed	The shipping label is listed. This whole line records the clerk's observation for one parcel.
or-claim	left=paper receipt;;right=digital receipt	A paper receipt is listed, or a digital receipt is listed. Each side can now be checked against the same note.
or-claim	bar=vertical bar	The vertical bar joins those two whole claims. We can read it out loud as the word or.
or-claim	verdict=comes back true	The claim comes back true. The digital entry supplies one of the two ways to satisfy it, even with no paper entry.
or-both	both=both receipts	Inclusive or also allows both receipts. After adding a paper copy on a separate example note, the same claim still comes back true.
# grouping	Two readings of the checklist
trees-full	ltop=top word on the left	The top word on the left is and. As in the shop's earlier parcel rule, both branches underneath it have to hold.
trees-full	llabel=one branch;;lchoice=other branch	One branch requires the label. The other branch gives the clerk a choice between the two receipts.
trees-full	lparen=parentheses enclose the choice	The parentheses enclose the choice. Either path through those parentheses still leaves a shipping label to account for.
trees-full	rtop=top word on the right	The top word on the right is or. That single change gives the digital receipt a different job.
trees-full	rpair=label and paper;;rdigital=digital branch	The label and paper receipt form one branch together. The digital branch stands on its own, all the way up to the top.
trees-full	badges=both readings pass	With a label and a digital receipt listed, both readings pass. These are the two verdicts from the playground for that note.
full-kr	amp=ampersand	In the full claim, the ampersand joins the shipping label to the pair of receipt claims inside the parentheses.
full-kr	closers=two closing parentheses;;inner=The first closes;;outer=The second closes	There are two closing parentheses at the end. The first closes the last membership claim. The second closes the choice between receipts.
# missing	The digital receipt by itself
trees-only	note=only the digital receipt	A second dispatch note lists only the digital receipt. The missing entry that matters to the clerk is the shipping label.
trees-only	lchoice=receipt branch succeeds	The receipt branch succeeds on the left. Its parent still requires the separate label branch, and the note has nothing to supply there.
trees-only	lbadge=false for the checklist	The playground returns false for the checklist. The clerk keeps the paperwork open until the label is on the note.
trees-only	rdigital=digital branch	On the right, the digital branch goes straight to or. Once that branch succeeds, the pair on the other side can fail.
trees-only	rbadge=true for this reading	The playground returns true for this reading. It has evaluated the parentheses exactly as written, even though the shop requires a label.
# rows	Where the readings disagree
table	headers=truth table	A truth table lays out the possible entries. Each row describes one note, and the last two columns show what the readings say about it.
table	empty=without a label	These four rows cover the notes without a label. The checklist fails on every row because it always requires that entry.
table	off=no digital receipt	With no digital receipt either, the other reading fails too. A paper receipt alone still needs a label on its branch.
table	differ=digital receipt is listed	Where a digital receipt is listed, the other reading passes. That happens once with paper absent and once with paper present.
table	count=two rows	Those two rows are the only disagreements out of eight. When a label is present, either reading just needs at least one receipt.
precedence	and=without parentheses	Without parentheses, Nibli groups and more tightly than or. It pairs the label with the paper receipt before considering the digital entry.
precedence	correct=parentheses around the receipts	Writing the parentheses around the receipts makes the intended requirement visible, even to someone who has never seen that ordering rule.
# operators	Exactly one, both or neither
operators	xor=exactly one	Sometimes a clerk really does mean exactly one receipt. The little caret spells exclusive or. A second receipt changes the answer.
operators	xor-one=just the digital receipt;;xor-two=both receipts listed	With just the digital receipt, exclusive or is true. With both receipts listed, exclusive or turns false. Inclusive or stays true in both cases.
operators	iff=if and only if	The last column reads if and only if. It compares the answers to the two receipt claims. They have to agree.
operators	iff-both=both receipts are listed;;iff-none=both entries are absent	When both receipts are listed, the answers agree. They also agree if both entries are absent. A single receipt makes them different.
# absence	What the missing paper entry supports
absence	tilde=wavy mark	The wavy mark before the paper receipt claim means not. It applies to that one claim about this note.
absence	badge=verdict is true	The verdict is true. The inner search for a paper receipt comes back false, so the negated claim succeeds on this note.
absence	closed=closed-world assumption	The playground calls this the closed-world assumption. The answer depends on the records available when the clerk runs the check.
absence	paper=paper receipt might	A paper receipt might still be on the counter. To establish that someone checked the counter and found none, the clerk would need a record of that check.
# premise	What the clerk can record
refusal	input=paper or digital	Suppose the clerk hears only that a receipt exists, paper or digital, and enters that alternative as a premise in a fresh knowledge base.
refusal	refused=bare disjunction	The playground calls this a bare disjunction. It refuses to store the alternative because neither individual receipt was established.
refusal	zero=zero assertions	The status shows zero assertions. A truth table tells us when a claim would pass. The engine also has a rule about what it can store.
repair	fact=digital copy	The clerk can see the digital copy in the email record. That gives the clerk a specific entry to put on the note.
repair	verdict=evaluating the alternative	Evaluating the alternative now returns true. The recorded digital receipt supports it, and the paper receipt can remain unconfirmed.
# pickup	A pickup notice at the same counter
pickup	options=text or by email	The same shop sends pickup notices by text or by email. Either way, the clerk needs the shelf number so staff can find the parcel.
pickup	shelf=shelf number after the choice	Put the shelf number after the choice, joined by and. The parentheses now come first, while the mandatory entry comes last.
pickup	wrong=text entry alone	The text entry alone would pass a reading that paired the shelf number only with email. The intended checklist still calls for a shelf.
pickup-complete	badge=add the shelf number	Add the shelf number to that text notice, and the intended claim passes. It would pass for an email with a shelf number too.
pickup-complete	group=which entries belong together	The clerk decides which entries belong together. The parentheses carry that decision into the claim the engine evaluates.
pickup-complete	next=what follows	Next we'll look at what follows from a set of records, and how one possible counterexample can settle the issue.
# short-story	
short-note	digital=digital receipt	A digital receipt is the only entry on a parcel shop's dispatch note. The clerk still needs a shipping label to close the paperwork.
short-note	choice=paper or digital	The receipt can be paper or digital. Those are the two alternatives the shop accepts, and either one can go alongside the label.
short-compare	wrong=first reading;;outside=last branch	The first reading puts the label and the paper receipt together, then says or digital. A digital receipt can take that last branch all by itself.
short-compare	wpass=reading passes;;right=two receipts together	That reading passes with the label missing. The clerk moves the parentheses to put just the two receipts together.
short-compare	required=shipping label;;right=receipt part	The second reading requires a shipping label and either receipt. The digital entry settles the receipt part of the checklist.
short-compare	rfail=whole claim false	The missing label still makes the whole claim false. Now the check keeps this parcel's paperwork open until its label is listed.
````

</details>

<details><summary>build/art.py</summary>

````python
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

# A physical parcel sits alongside the dispatch note it travels with.
b=top('NEURO-SYMBOLIC LESSON 6','The dispatch counter')
b+=path('M 92 332 L 302 252 L 509 325 L 302 414 Z',MUTED,3,'#34303b')
b+=path('M 92 332 L 302 414 L 302 597 L 92 510 Z',MUTED,3,'#201e28')
b+=path('M 302 414 L 509 325 L 509 504 L 302 597 Z',MUTED,3,'#17161e')
b+=path('M 194 294 L 401 370 L 401 426 L 374 438 L 374 381 L 166 305 Z',EDGE,2,'#696273')
b+=txt('parcel',84,666,'Parcel at the counter',31,INK,DISPLAY)+box(597,201,620,440)
b+=txt('note',639,270,'Dispatch note',43,INK,DISPLAY)+path('M 639 299 H 1173')
for i,(key,val) in enumerate([('label','Shipping label'),('digital','Digital receipt')]):
    y=384+105*i;b+=box(642,y-28,26,26,PANEL, MUTED,4)+path(f'M 648 {y-15} l 5 6 l 11 -14',INK,3)
    b+=txt(key,696,y,val,37)
b+=sub('paper',643,590,'Two entries from the clerk')
make('counter',b,{k:k for k in ('parcel','note','label','digital')})

b=top('THE SHOP’S CHECKLIST','When the clerk can close the note')
b+=box(64,218,485,270)+box(658,218,557,270)
b+=sub('h-label',102,274,'REQUIRED')+txt('label',102,376,'Shipping label',43,INK,DISPLAY)
b+=txt('plus',605,368,'+',49,MUTED,MONO,'middle')+sub('h-receipt',695,274,'AT LEAST ONE')
b+=txt('choice',695,375,'Paper or digital',45,INK,DISPLAY)+txt('receipt',695,430,'receipt',35,MUTED)
b+=txt('goal',64,600,'The choice begins with the receipts.',39,INK,DISPLAY)
make('policy',b,{k:k for k in ('label','choice','goal')})

b=top('THE CLERK’S RECORDS','Two entries in the playground')
b+=box(64,202,1150,336)+sub('entries-title',102,260,'KNOWLEDGE BASE')
t={}
b=add_capture(b,t,excerpt('inclusive','entry-lines',['kb-text-ink'],{'rawlabel':'kb-text/ShippingLabel/1','rawdigital':'kb-text/DigitalReceipt/1'},(99,310,1075,148),30))
b+=txt('explain',67,624,'Each line records one entry on this dispatch note.',32)
make('entries',b,t)

b=top('READING THE KR','One claim about one list')
b+=box(63,202,1153,160)+code('code',99,303,[('p','member'),('o','('),('a','ShippingLabel'),('comma',', '),('s','DispatchNote'),('end',').')],39)
b+=sub('p1',72,429,'FIRST PLACE')+sub('p2',680,429,'SECOND PLACE')
b+=txt('first-note',72,485,'The entry',36)+txt('second-note',680,485,'The list',36)
b+=txt('read',70,629,'The shipping label is listed on the dispatch note.',34,INK,DISPLAY)
make('syntax',b,{'pred':'p','first':'a','second':'s','read':'read'})

for name,shot,items in [('or-claim','inclusive','Digital receipt'),('or-both','two-inclusive','Paper receipt and digital receipt')]:
    b=top('INCLUSIVE OR','Either receipt can support the claim')
    b+=box(64,202,1152,174)+code('row1',100,273,[('left','member(PaperReceipt, DispatchNote)'),('separator',' '),('bar','|')],33)+code('row2',100,336,[('right','member(DigitalReceipt, DispatchNote).')],33)
    b+=sub('kb-label',67,454,'RECEIPTS ON THE NOTE')+txt('listed',67,519,items,35,INK,DISPLAY)
    b+=sub('result-label',814,454,'PLAYGROUND VERDICT')
    t={'left':'left','right':'right','bar':'bar','both':'listed'}
    b=add_capture(b,t,badge(shot,'verdict',813,479,152,63))
    make(name,b,t)

b=top('THE CLAIM IN NIBLI KR','The label stays outside the choice')
b+=box(64,183,1150,390)
b+=code('line1',99,257,[('label-claim','member(ShippingLabel, DispatchNote)')],33)
b+=code('line2',99,319,[('amp','&'),('gap',' '),('group-open','(')],33)
b+=code('line3',154,385,[('paper-claim','member(PaperReceipt, DispatchNote)')],33)
b+=code('line4',154,451,[('bar','| '),('digital-claim','member(DigitalReceipt, DispatchNote'),('member-close',')')],33)
b+=code('line5',139,520,[('group-close',')'),('period','.')],33)
b+=txt('reading',65,650,'Shipping label and either receipt',36,INK,DISPLAY)
make('full-kr',b,{'amp':'amp','closers':['member-close','group-close'],'inner':'member-close','outer':'group-close'})

def two_trees(name,with_label):
    note='Shipping label and digital receipt' if with_label else 'Digital receipt only'
    b=top('GROUPING A CLAIM','The same words, two readings')
    b+=sub('note-heading',65,202,'DISPATCH NOTE')+txt('note',305,202,note,32)
    t={'note':'note','ltop':'l-root','rtop':'r-root','llabel':'l-a','lchoice':'l-sub','rdigital':'r-c','rpair':'r-sub','lparen':'l-group'}
    for offset,side,heading,atoms,formula in [
        (64,'l','Shop checklist',('AND','Label','OR','Paper','Digital'),[('l-lead','Label AND '),('l-group','(Paper OR Digital)')]),
        (656,'r','Other reading',('OR','AND','Digital','Label','Paper'),[('r-group','(Label AND Paper)'),('r-tail',' OR Digital')])]:
        x=offset
        b+=box(x,244,560,365)+txt(side+'-name',x+27,292,heading,30,INK,DISPLAY)
        b+=code(side+'-formula',x+27,341,formula,27)
        root=x+267
        if side=='l':a=x+117;c=x+390
        else:a=x+194;c=x+444
        b+=path(f'M {root} 410 V 423 H {a} V 448 M {root} 423 H {c} V 448',MUTED)
        split=c if side=='l' else a
        end1,end2=split-81,split+85
        b+=path(f'M {split} 472 V 490 H {end1} V 515 M {split} 490 H {end2} V 515',MUTED)
        b+=txt(side+'-root',root,404,atoms[0],32,INK,MONO,'middle')
        b+=txt(('l-a' if side=='l' else 'r-sub'),a,469,atoms[1],29,INK,BODY,'middle')
        b+=txt(('l-sub' if side=='l' else 'r-c'),c,469,atoms[2],29,INK,BODY,'middle')
        for i,(px,value) in enumerate(zip((end1,end2),atoms[3:])): b+=txt(side+'-leaf'+str(i),px,543,value,26,INK,BODY,'middle')
        b+=sub(side+'-result',x+25,590,'PLAYGROUND')
        b=add_capture(b,t,badge(('both-' if with_label else 'digital-')+('intended' if side=='l' else 'other'),side+'badge',x+233,551,112,48))
    # Vidni models each imported badge independently, so both are cued on the same spoken phrase.
    make(name,b,t)
two_trees('trees-full',True)
two_trees('trees-only',False)

b=top('TRUTH TABLE','Four notes without a shipping label')
b+=txt('empty',65,204,'Shipping label absent in every row',31,MUTED)
cols=[81,300,540,792,1048]
heads=['Paper','Digital','Checklist','Other','Compare']
for i,(x,h) in enumerate(zip(cols,heads)):b+=txt('h'+str(i),x,276,h,29,INK,DISPLAY)
b+=path('M 64 298 H 1215')
t={'headers':['h2','h3'],'empty':'empty','off':['d0','d2'],'differ':['d1','d3'],'count':['res1','res3']}
for i,(paper,dig) in enumerate(((False,False),(False,True),(True,False),(True,True))):
    y=351+i*71
    for key,x,val in zip(['p','d','a','b','res'],cols,['Yes' if paper else 'No','Yes' if dig else 'No','FALSE','TRUE' if dig else 'FALSE','Differ' if dig else 'Agree']):
        b+=txt(key+str(i),x,y,val,29,INK if key!='res' else MUTED,MONO)
    b+=path(f'M 64 {y+20} H 1215')
b+=txt('summary',65,663,'With a label present, the two readings agree in all four cases.',26,MUTED)
make('table',b,t)

b=top('PRECEDENCE','How Nibli reads the ungrouped line')
for i,(label,parts) in enumerate([('Without parentheses',[('plain','Label AND Paper OR Digital')]),('Nibli groups AND first',[('and','(Label AND Paper)'),('rest',' OR Digital')]),('Shop checklist',[('required','Label AND '),('correct','(Paper OR Digital)')])]):
    y=213+i*143;b+=sub('caption'+str(i),69,y,label.upper())+code('form'+str(i),68,y+69,parts,44)
make('precedence',b,{'and':'and','correct':'correct'})

b=top('TWO MORE CONNECTIVES','Compare the two receipt claims')
b+=txt('guide',64,208,'Each column checks the same paper and digital entries.',29,MUTED)
pos=[82,324,610,957]
for i,(x,val) in enumerate(zip(pos,['Receipts listed','Inclusive OR','Exclusive OR','If and only if'])):
    b+=txt('h'+str(i),x,286,val,27,INK,DISPLAY)
for i,(x,val) in enumerate(zip(pos[1:],['|','^','<->'])):b+=txt('op'+str(i),x,337,val,35,INK,MONO)
b+=path('M 64 359 H 1215')
for i,(row,vals) in enumerate([('Neither',('FALSE','FALSE','TRUE')),('Digital only',('TRUE','TRUE','FALSE')),('Paper only',('TRUE','TRUE','FALSE')),('Both',('TRUE','FALSE','TRUE'))]):
    y=421+i*67;b+=txt('list'+str(i),pos[0],y,row,29)
    for j,(x,val) in enumerate(zip(pos[1:],vals)):b+=txt(f'v{i}-{j}',x,y,val,30,INK,MONO)
    b+=path(f'M 64 {y+16} H 1215')
make('operators',b,{'xor':'op1','xor-one':'v1-1','xor-two':'v3-1','iff':['h3','op2'],'iff-both':'v3-2','iff-none':'v0-2'})

b=top('NEGATION','No paper receipt is listed')
b+=box(64,194,1149,104)+code('claim',91,263,[('tilde','~'),('body','member(PaperReceipt, DispatchNote).')],39)
t={'tilde':'tilde','paper':'object'}
b+=sub('result-label',66,367,'PLAYGROUND VERDICT')
b=add_capture(b,t,badge('absent','badge',398,321,142,62))
b+=sub('explanation',66,425,'FROM THE PLAYGROUND EXPLANATION')
b=add_capture(b,t,excerpt('absent','why',['why/closed-world assumption/1','why/nothing known contradicts it/1'],{'closed':'why/closed-world assumption/1'},(65,446,1146,104),12))
b+=txt('object',66,640,'A paper receipt could still be on the counter.',34,INK,DISPLAY)
make('absence',b,t)

b=top('ASSERTING A PREMISE','The alternative goes into an empty knowledge base')
b=b.replace('font-size="52"','font-size="42"')
b+=box(64,177,1152,137)+code('first',92,229,[('inp-left','member(PaperReceipt, DispatchNote) |')],32)+code('second',92,284,[('inp-right','member(DigitalReceipt, DispatchNote).')],32)
b+=sub('reason',65,368,'PLAYGROUND REFUSAL')
t={'input':['inp-left','inp-right']}
b=add_capture(b,t,excerpt('refusal','error',['error-ink'],{'refused':'error/bare disjunction/1'},(65,385,1146,224),14))
b=add_capture(b,t,excerpt('refusal','status',['status/candidate discarded/1','status/0 asserted, 1 error/1'],{'zero':'status/0 asserted, 1 error/1'},(65,624,1000,60),16))
make('refusal',b,t)

b=top('RECORD WHAT WAS OBSERVED','One receipt supports the alternative')
b+=sub('note',65,224,'KNOWLEDGE BASE')
t={}
b=add_capture(b,t,excerpt('repair','fact',['kb-text-ink'],{'fact':'kb-text/DigitalReceipt/1'},(65,240,1058,91),23))
b+=sub('h',65,397,'CLAIM TO EVALUATE')+code('r1',65,461,[('q1','member(PaperReceipt, DispatchNote) |')],33)+code('r2',65,513,[('q2','member(DigitalReceipt, DispatchNote).')],33)
b+=sub('result',65,626,'PLAYGROUND VERDICT')
b=add_capture(b,t,badge('repair','verdict',400,573,146,65))
make('repair',b,t)

for name,completed in [('pickup',False),('pickup-complete',True)]:
    b=top('THE PICKUP COUNTER','Where to find the parcel')
    b+=sub('title-note',68,220,'PICKUP NOTE')+txt('entries',68,278,'Text notice and shelf number' if completed else 'Text notice only',37,INK,DISPLAY)
    b+=box(64,331,1152,126)+code('form',98,410,[('options','(Text OR Email)'),('join',' AND '),('shelf','Shelf number')],46)
    t={'options':'options','shelf':'shelf','group':'options','next':'next','wrong':'wrong'}
    if completed:
        b+=sub('v',67,530,'PLAYGROUND VERDICT')
        b=add_capture(b,t,badge('pickup-complete','badge',405,479,148,65))
        b+=txt('next',67,630,'Next lesson · What follows from the records',32,MUTED)
    else:
        b+=sub('other',67,528,'OTHER READING')+code('wrong-form',67,595,[('wrong','Text'),('rest',' OR (Email AND Shelf number)')],34)
    make(name,b,t)

def shorttop(title):
    return txt('brand',36,47,'// NEURO-SYMBOLIC LESSON 6',22,ACC,MONO)+txt('title',36,113,title,43,INK,DISPLAY)
b=shorttop('The missing shipping label')
b+=box(36,183,648,194)+sub('note',65,235,'DISPATCH NOTE')+txt('digital',65,314,'Digital receipt only',44,INK,DISPLAY)
b+=sub('policy',39,454,'SHOP CHECKLIST')+txt('label',39,522,'Shipping label',39)+txt('choice',39,586,'and a paper or digital receipt',36)
make('short-note',b,{'digital':'digital','choice':'choice'},(720,660))
b=shorttop('One note, two readings')
b+=txt('note',37,168,'Only a digital receipt is listed.',29,MUTED)
t={}
for i,(title,formula,shot,key,resultkey) in enumerate([('First reading','(Label AND Paper) OR Digital','digital-other','wrong','wpass'),('Shop checklist','Label AND (Paper OR Digital)','digital-intended','right','rfail')]):
    y=208+i*223;b+=box(36,y,648,193)+txt('title'+str(i),61,y+49,title,32,INK,DISPLAY)
    chunks=([('wrong','(Label AND Paper)'),('short-or',' OR '),('outside','Digital')] if i==0 else [('required','Label'),('short-and',' AND '),('right','(Paper OR Digital)')])
    b+=code('formula'+str(i),61,y+105,chunks,32)
    b+=txt('result'+str(i),61,y+161,'Playground',24,MUTED)
    b=add_capture(b,t,badge(shot,resultkey,242,y+118,102,48));t[key]=key
t.update(outside='outside',required='required')
make('short-compare',b,t,(720,660))
````

</details>

<details><summary>build/author.py</summary>

````python
"""Regenerate the initial Lesson 6 script and measured scene declarations."""
import json
import re
from collections import Counter
from pathlib import Path
from art import P, scenes

sections={}
lines=[]
numbers=Counter()
for row in (P/'build/story.tsv').read_text().splitlines():
    if row.startswith('# '):
        section,chapter=row[2:].split('\t')
        sections[section]=chapter
        continue
    scene,raw,narration=row.split('\t')
    numbers[section]+=1
    cut='short' if section=='short-story' else 'long'
    cue_list=[]
    for term in raw.split(';;'):
        target,phrase=term.split('=',1)
        assert phrase.lower() in narration.lower(), (scene,phrase,narration)
        for key in (['lbadge','rbadge'] if target=='badges' else [target]):
            assert key in scenes[scene]['targets'],(scene,key)
            # The editor resolves spoken phrases case-insensitively. Use its printed capitalization.
            start=narration.lower().index(phrase.lower())
            cue_list.append(dict(id='focus-'+str(len(cue_list)+1),target=key,phrase=narration[start:start+len(phrase)]))
    lines.append(dict(id=f'v04-{section}-{numbers[section]:02d}',section=section,show=narration,
        scene=scene,source='notes.md#v04-'+section,only=[cut],emphasis=cue_list))

header="""schema = 1
[meta]
title = "And, Or and Not at the Parcel Shop"
subtitle = "Reasoning from First Principles"
language = "en"
strict = true
default_scene = "counter"

[voice]
draft = "piper:en_US-joe-medium"
length_scale = 1.04
respell = [{ text = "Nibli", say = "Nibbly" }]
heard_as = [{ heard = "nibbly", means = "nibli" }]

[emphasis]
min_duration = 3.0

[timing]
lead_in = 0.6
line_gap = 0.32
section_gap = 0.65
tail = 1.2

[style]
theme = "../themes/quine"

[lint]
banned = ['\\bquestions?\\b', 'pause and', 'predict what', 'UNDETERMINED']

[[cuts]]
id = "long"
aspect = "16:9"
captions = "both"
platforms = ["youtube"]

[[cuts]]
id = "short"
aspect = "9:16"
captions = "burned"
platforms = ["youtube-shorts"]

[music]
track = "none"

[publish]
description = "The parcel shop requires a shipping label and at least one receipt. Two readings of its checklist agree until a digital receipt is the only entry on a dispatch note."
tags = ["neuro-symbolic reasoning", "Nibli KR", "symbolic reasoning", "logic"]

[publish.titles]
youtube = "And, Or and Not at the Parcel Shop | Neuro-Symbolic Lesson 6"
youtube-shorts = "The Missing Shipping Label | Neuro-Symbolic Lesson 6"
"""
def val(v):
    if isinstance(v,dict):
        return '{ '+', '.join(k+' = '+val(x) for k,x in v.items())+' }'
    if isinstance(v,list):
        return '['+', '.join(val(x) for x in v)+']'
    return json.dumps(v,ensure_ascii=False)
source=header
for section,title in sections.items():
    source+=f'\n[sections.{section}]\nlabel = ""\nchapter = {val(title)}\n'
for line in lines:
    source+='\n[[lines]]\n'+''.join(f'{k} = {val(v)}\n' for k,v in line.items())
for name,scene in scenes.items():
    used={c['target'] for line in lines if line['scene']==name for c in line['emphasis']}
    if not used:continue
    source+=f'\n[scenes.{name}]\nkind = "image"\nurl = {val(scene["url"])}\nscale = 3\n'
    for key,target in scene['targets'].items():
        if key in used:
            source+=f'\n[scenes.{name}.targets.{key}]\n'+''.join(f'{k} = {val(v)}\n' for k,v in target.items())
(P/'vidni.toml').write_text(source)
counts={c:dict(lines=sum(c in l['only'] for l in lines),cues=sum(len(l['emphasis']) for l in lines if c in l['only']),
               words=sum(len(re.findall(r"\b[\w]+(?:['’-][\w]+)*\b",l['show'])) for l in lines if c in l['only'])) for c in ['long','short']}
(P/'build/writing.json').write_text(json.dumps({'cuts':counts,'storyboard':lines},indent=2)+'\n')
notes="""# And, Or and Not at the Parcel Shop

**Neuro-Symbolic Lesson 6 · V04**

The clerk at the familiar parcel counter is closing a new dispatch note. The shop’s invented paperwork policy requires a shipping label and at least one receipt. Each statement is about an entry on this note. A second note listing only the digital receipt reveals exactly where the two readings part.

## Narration and storyboard

"""
for section,chapter in sections.items():
    notes+=f'<a id="v04-{section}"></a>\n### {chapter or "Standalone Short · The Missing Shipping Label"}\n\n'
    subset=[line for line in lines if line['section']==section]
    notes+='\n\n'.join(l['show'] for l in subset)+'\n\n'
    notes+='| Recording line | Scene | Measured emphasis |\n|---|---|---|\n'
    for line in subset:
        mentions=' · '.join(f'“{c["phrase"]}” → {c["target"]}' for c in line['emphasis'])
        notes+=f'| {line["id"]} | {line["scene"]} | {mentions} |\n'
    notes+='\n'
(P/'build/narration.txt').write_text('\n'.join(l['show'] for l in lines)+'\n')
notes+="""## Language and evidence

The predicate `member(entry, list)` expresses membership. Each of Label, Paper and Digital in the diagrams abbreviates a whole claim about the same dispatch note. The parentheses join those claims. In the executable lines the list is `DispatchNote` and the entry names are `ShippingLabel`, `PaperReceipt` and `DigitalReceipt`. The pickup variation uses `TextNotice`, `EmailNotice` and `ShelfNumber` on `PickupNote`. A handwritten or emailed receipt can coexist with its other copy.

| Intended checklist | Other grouping | Without parentheses |
|---|---|---|
| `L & (P OR D)` | `(L & P) OR D` | AND binds before OR, giving the second grouping. |

The diagrams spell the connectives in words. In KR, AND is `&`, inclusive OR is `|`, exclusive OR is `^` and equivalence is `<->`. Unary `~` applies to the following single predication in this lesson. The host puts `? ` before a line to evaluate it. The playground has a separate field for that operation.

The public language contract specifies grouping, precedence and operators. The committed lexicon defines the predicate and its two places. The reasoner implements the admission rule for bare disjunctions. The unit of evidence in this lesson is a recorded entry. The clerk's knowledge base contains positive observations. A missing paper entry can support a negated claim under the engine's closed-world reading. Determining whether a paper receipt is on the counter takes a separate observation. [Language contract, sections 6 and 14](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/NIBLI_KR.md) · [Predicate vocabulary](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/nibli-lexicon/src/corpus/predicates.rs) · [Premise admission](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/nibli-reason/src/kb.rs)

**Coverage.** CH04.01 and CH07.01 are taught in the entry, inclusive OR, grouping and negation scenes. APP-A.01 covers the four binary operators on whole claims. APP-D.03 covers their spellings and the precedence example. The course glossary and the full precedence order remain reference material. The pickup notice supplies a second use with the mandatory item last. The optional companion activity is `found.connectives-scope`.

### Playground reference

For the first dispatch note, enter these two facts in the knowledge base.

```text
member(ShippingLabel, DispatchNote).
member(DigitalReceipt, DispatchNote).
```

Review the encoding. Evaluate these one at a time in the separate claim field.

```text
member(ShippingLabel, DispatchNote) & (member(PaperReceipt, DispatchNote) | member(DigitalReceipt, DispatchNote)).
(member(ShippingLabel, DispatchNote) & member(PaperReceipt, DispatchNote)) | member(DigitalReceipt, DispatchNote).
```

Both give TRUE. For the second dispatch note, keep only the digital entry in a fresh knowledge base and review that encoding. The first claim gives FALSE and the second gives TRUE. The [digital-only transcript](../../../nibli/book/editorial/youtube-course/fixtures/V04/parcel-row-001.off.txt) also shows the unparenthesized form and all the receipt operators.

The language orders its operators from tightest to loosest as `~`, deontic or tense prefixes, `&`, `|`, `^`, `<->`, then `->`. The last associates to the right. This lesson uses explicit parentheses whenever the position of the choice matters.

**Production evidence.** The ten parcel sessions have expectations saved before execution and both materialization profiles. The original engineering fixtures are the historical V04 case. For the table, label absent and digital present are the only two disagreements, once for each value of paper. [Dispatch fixtures and transcripts](../../../nibli/book/editorial/youtube-course/fixtures/V04/parcel-notes.md)

The bundled playground was replayed in Chromium. Each embedded excerpt contains the original PNG bytes. Its text and verdict bounds come from the DOM of that capture; the camera frames the relevant region. The absence shot shows the playground’s own closed-world explanation, the refusal has its own pane, and the paired badges are the actual evaluated results. [Browser replay and raw captures](build/playground/receipt.json)
"""
(P/'notes.md').write_text(notes)
print('Authored',counts)
````

</details>

<details><summary>build/capture_playground.mjs</summary>

````javascript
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
const label='member(ShippingLabel, DispatchNote)',paper='member(PaperReceipt, DispatchNote)',digital='member(DigitalReceipt, DispatchNote)';
const inclusive=paper+' | '+digital+'.',intended=label+' & ('+paper+' | '+digital+').',other='('+label+' & '+paper+') | '+digital+'.',implicit=label+' & '+paper+' | '+digital+'.';
const xor=paper+' ^ '+digital+'.',iff=paper+' <-> '+digital+'.',negative='~'+paper+'.';
const textNotice='member(TextNotice, PickupNote)',email='member(EmailNotice, PickupNote)',shelf='member(ShelfNumber, PickupNote)';
const pickup='('+textNotice+' | '+email+') & '+shelf+'.',pickupOther=textNotice+' | ('+email+' & '+shelf+').';
assert.ok(process.env.FONTCONFIG_FILE,'Run in the pinned Vidni Nix shell');
const fontconfigSha256=createHash('sha256').update(await readFile(process.env.FONTCONFIG_FILE)).digest('hex');
const blockedOrigins=new Set();
const checks=[];const captures=[];const pageErrors=[];let page;
const kr=async()=>{await page.locator('button.tab').filter({hasText:/nibli kr/i}).first().click();};
const back=async()=>{await page.locator('button.tab').filter({hasText:/back-translation/i}).first().click();};
async function fresh(kb,claim=inclusive){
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
 const terms=[label,paper,digital,'ShippingLabel','PaperReceipt','DigitalReceipt','DispatchNote','Use reviewed encoding','TRUE','FALSE','bare disjunction','no representable content','negation','no evidence','no fact','absence','Nothing known','not known','cannot establish','is not','1 asserted','2 asserted','closed-world assumption','nothing known contradicts it','0 asserted, 1 error','candidate discarded','KB not loaded','no witness found','refused','rejected','[given]'];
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
 await fresh(label+'.\n'+digital+'.',inclusive);await back();
 assert.match(await page.locator('.back-translation').innerText(),/shippinglabel/i);
 await shot('note');await approve();await kr();
 await verdict('inclusive',inclusive,'TRUE');
 await verdict('both-intended',intended,'TRUE');await verdict('both-other',other,'TRUE');
 await reviewed(digital+'.',intended);
 await verdict('digital-intended',intended,'FALSE');await verdict('digital-other',other,'TRUE');
 await verdict('precedence',implicit,'TRUE');
 await verdict('one-xor',xor,'TRUE');await verdict('one-iff',iff,'FALSE');
 await verdict('absent',negative,'TRUE');
 const absence=await page.locator('.proof-why-text').innerText();
 assert.match(absence,/no|nothing|cannot|absence|lack|negation|not /i);
 const bothReceipts=paper+'.\n'+digital+'.';await reviewed(bothReceipts,inclusive);
 await verdict('two-inclusive',inclusive,'TRUE');await verdict('two-xor',xor,'FALSE');await verdict('two-iff',iff,'TRUE');
 await fresh(inclusive,paper+'.');await approve();
 const error=page.locator('.main-row .translate-error');await error.waitFor();
 assert.match(await error.innerText(),/bare disjunction|refused|rejected|no representable content|failed/i);
 assert.match(await page.locator('.kb-status-bar').first().innerText(),/0 asserted, 1 error/i);
 await shot('refusal');checks.push('The browser refuses the compound receipt premise.');
 await reviewed(digital+'.',inclusive);await verdict('repair',inclusive,'TRUE');
 await reviewed(textNotice+'.',pickup);
 await verdict('pickup-missing',pickup,'FALSE');await verdict('pickup-misplaced',pickupOther,'TRUE');
 await reviewed(textNotice+'.\n'+shelf+'.',pickup);await verdict('pickup-complete',pickup,'TRUE');
 assert.deepEqual(pageErrors,[]);
 const receipt={date:'2026-11-21',surface:'Bundled Dioxus playground running on loopback',manifest,playgroundWasmSha256,fontconfigSha256,blockedRemoteOrigins:[...blockedOrigins],viewport:[1280,720],scale:3,browser:await browser.version(),checks,pageErrors,captures,allPassed:true};
 await writeFile(out+'/receipt.json',JSON.stringify(receipt,null,2)+'\n');console.log('PASS',checks.length,'browser checks;',captures.length,'captures');
}catch(e){if(page){await page.screenshot({path:out+'/failure.png'});await writeFile(out+'/failure.txt',await page.locator('body').innerText());}throw e;}
finally{await browser.close();await new Promise(r=>server.close(r));}
````

</details>

<details><summary>build/run_fixtures.py</summary>

````python
import hashlib, importlib.util, json, os, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode=True
root=Path(__file__).resolve().parents[4]
engine=root/'nibli'; course=engine/'book/editorial/youtube-course'; folder=course/'fixtures/V04'
spec=importlib.util.spec_from_file_location('fixture_runner',course/'tools/run_fixtures.py')
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
prior=json.loads((course/'fixtures/V03a/parcel-results.json').read_text())
manifest=json.loads((folder/'parcel-expectations.json').read_text())
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
results=[]
for name,hashes in manifest['sessions'].items():
    p=folder/(name+'.nibli'); x=p.with_suffix('.expect.json')
    assert sha(p)==hashes['input'] and sha(x)==hashes['expectation']
    expect=json.loads(x.read_text())
    for profile in ['off','on']:
        env={k:v for k,v in os.environ.items() if not k.startswith('NIBLI_')}
        env.update(NIBLI_WASM_PATH=str(engine/'target/wasm32-wasip2/debug/nibli.wasm'),NIBLI_QUIET='1',NIBLI_EXISTENTIAL_IMPORT='0',NIBLI_MAX_CHAIN_DEPTH='10',NIBLI_MATERIALIZE={'off':'0','on':'1'}[profile])
        run=subprocess.run([prior['loader'],'--library-path',prior['library_path'],str(engine/'target/debug/nibli-host')],input='\n'.join(line for line in p.read_text().splitlines() if not line.startswith('#'))+'\n:quit\n',text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,cwd=engine,env=env,timeout=300)
        start=run.stdout.find('nibli> ');out=run.stdout[start:] if start>=0 else run.stdout
        p.with_suffix('.'+profile+'.txt').write_text(out)
        found=m.blocks(out,'nibli> ');problems=m.check(expect,found,profile)
        if run.returncode: problems.append('host exited '+str(run.returncode))
        facts=[b['text'] for b in found if b['input']==':facts']
        if facts and (len(facts)!=2 or facts[0]!=facts[1]): problems.append('repeated evaluation changed the assertion listing')
        results.append({'session':name,'profile':profile,'expectations':len(expect['expect']),'repeated_facts_unchanged':not facts or facts[0]==facts[1],'problems':problems})
        print(name,profile,'PASS' if not problems else problems,flush=True)
result={'date':'2026-11-21','engine':m.engine_identity(engine),'binary_execution':'Existing unchanged host and component, using installed compatible Nix glibc loader; not freshly rebuilt.','loader':prior['loader'],'library_path':prior['library_path'],'expectations_written_before_fixture_execution':True,'planning_probes_preceded_fixture_authoring':False,'profiles':{'materialization':['off','on'],'existential_import':False,'depth':10},'results':results,'checks':sum(x['expectations'] for x in results),'all_passed':all(not x['problems'] for x in results)}
(folder/'parcel-results.json').write_text(json.dumps(result,indent=2)+'\n')
assert result['all_passed'],result
print('PASS',result['checks'],'expectations across both profiles')
````

</details>

<details><summary>build/align_dtw.py</summary>

````python
import concurrent.futures,hashlib,json,os,subprocess
from pathlib import Path
P=Path(__file__).resolve().parents[1]
MODEL_SHA='a03779c86df3323075f5e796cb2ce5029f00ec8869eee3fdfb897afe36c6d002'
assert hashlib.sha256(Path(os.environ['VIDNI_WHISPER_MODEL']).read_bytes()).hexdigest()==MODEL_SHA
# V04_VOICE=takes aligns the recorded narration; the default is the draft voice.
TAKES=os.environ.get('V04_VOICE')=='takes'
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

````python
"""Advisory phrase intervals from the exact synthetic audio's pinned DTW tokens.
Never verifies cues. Explicit recognition substitutions are evidence, not script edits.
"""
import json,os,re
from pathlib import Path
P=Path(__file__).resolve().parents[1]
# V04_VOICE=takes prepares timings for the recorded narration; the default is the draft voice.
TAKES=os.environ.get('V04_VOICE')=='takes'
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

<details><summary>build/check_art.mjs</summary>

````javascript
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

````python
"""Inspect the actual diagnostic MP4s, native receipts and caption timelines."""
import hashlib,json,math,os,re,subprocess,tomllib
from pathlib import Path
P=Path(__file__).resolve().parents[1]
# V04_VOICE=takes inspects the recorded-voice review copies; the default is the draft voice.
VOICE='takes' if os.environ.get('V04_VOICE')=='takes' else 'draft'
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
    if cut=='short' and VOICE=='draft': assert 50<=duration<=55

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
            assert VOICE=='takes' and display['cutoff'] in ('scene change removes the target','end of cut')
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
    run(['ffmpeg','-v','error','-i',str(video),'-f','null','-'])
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

````sh
#!/usr/bin/env bash
# Run from the pinned Vidni Nix development shell.
set -euo pipefail
project=$(cd "$(dirname "$0")/.." && pwd)
repo=$(cd "$project/../.." && pwd)
cd "$repo"
export VIDNI_VOICES="$VIDNI_PINNED_VOICES"
: "${VIDNI_ASSISTANT:?run Vidni in assistant mode}"
vidni=./target/release/vidni
audit=./target/debug/vidni-v04-audit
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
  geometry) ./target/debug/v04-geometry ;;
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

````toml
[package]
name = "vidni-v04-audit"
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
name = "vidni-v04-audit"
version = "0.0.0"
dependencies = [
 "serde_json",
 "vidni-core",
 "vidni-media",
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

````rust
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

<details><summary>build/native/src/bin/v04-geometry.rs</summary>

````rust
use serde_json::json;
use std::{fs, path::Path};
use vidni_core::{release::Voice, validate, voices};
use vidni_media::build::{self, Setup};

fn main() -> Result<(), String> {
    let dir = Path::new("examples/nibli-v04-grouping-claims").canonicalize().map_err(|e| e.to_string())?;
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

<details><summary>build/review/recognition-substitutions.json</summary>

````json
{
  "long/draft/v04-grouping-03/focus-1": [
    "parentha sees and close the choice",
    1,
    "The local recognizer split parentheses into two tokens and heard enclose as and close."
  ]
}
````

</details>

<details><summary>build/review/check_encoded.py</summary>

````python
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

````python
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
