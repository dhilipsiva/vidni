# The Place You Leave Empty

**Neuro-Symbolic Lesson 5 · stable curriculum ID V03b · 2026-11-20**

This package follows the published Lesson 4. Its one objective: an argument place
left empty means "not stated", not "anything". The owner chose to stay with the
parcel shop of Lessons 2–4, using `carries`, and to write "some value" with a
variable only; the witness mark `?` stays with V11. The shop, its van and its log
are original fictional examples, not observations of real parcels.

## Production status

The main master, captioned main and vertical Short are complete with the owner's recorded voice. The creator reported uploading the full lesson on 2026-11-21. [Watch Lesson 5 on YouTube](https://www.youtube.com/watch?v=VB4imPiXErs&list=PLAQKTXMK9CyY&index=1) · [Final videos, captions and checks](#recorded-final) · [Publishing and sharing copy](out/publishing-copy.txt)

The main has 1,268 scripted words and the Short has 116. The production targets were about eight minutes for the main, with a 13-minute ceiling, and 45–60 seconds for the Short. The reviewed Short runs 44.002 seconds at the recorded pace.

Use the existing Piper en_US-joe-medium voice at length_scale 1.04. Every Vidni
command uses VIDNI_ASSISTANT=1. Native measured emphasis has a 3.0-second minimum;
several highlights may overlap. Natural speech continues while a highlight holds.
No audience questions, prediction tasks or response gaps belong in either cut.
All drafts use QUINE and Neuro-Symbolic Lesson 5 branding.

The existing page.html and .gitignore were created by `vidni new` and are unused
but preserved. Generated graphics, source DOM measurement receipts, scripts and
diagnostic media live in build/. No ownership, ratification or cue-verification
lock is written by hand. Synthetic review videos are diagnostic previews; they
are not owner-approved exports or a substitute for review of recorded narration.

## Narration and storyboard

Read these paragraphs as connected prose before recording individual stable
lines. The source for the fictional situation is this authored scenario; the
technical claims are grounded in R01–R05 below and the fixture and browser
receipts. Illustrations explain the model; playground pictures and verdicts are
real.

<a id="v03b-van"></a>
### The van and its log

Both parcels from our small shop met the dispatch checklist, and today they leave on the shop's van.

The driver keeps a log. Each note says which parcel the van carries, and where to, when that is known.

Parcel A's note says the van carries it to Riverside.

Nobody had written Parcel B's destination yet, so its note says only that the van carries it.

Welcome to Neuro-Symbolic Lesson 5. We're learning to make reasoning explicit, one step at a time.

Today we look at one small idea: what a place means when we leave it empty.

An empty place means not stated. Once that is clear, our claims and rules say exactly what we mean.

| Line | Picture / framing | Spoken emphasis → measured target |
|---|---|---|
| `v03b-van-01` | `van` · full illustration | “Both parcels” → `both` |
| `v03b-van-02` | `van` · full illustration | “Each note” → `log` |
| `v03b-van-03` | `van` · full illustration | “to Riverside” → `a-dest` |
| `v03b-van-04` | `van` · full illustration | “Nobody had written” → `b-dest` |
| `v03b-van-05` | `purpose` · full illustration | Keep context readable. |
| `v03b-van-06` | `purpose` · full illustration | “leave it empty” → `not-stated` |
| `v03b-van-07` | `purpose` · full illustration | “An empty place means not stated” → `goal` |

<a id="v03b-places"></a>
### Five places in one note

In Lesson 3, we saw that every predicate has a fixed number of places.

The predicate carries has five: the carrier, the cargo, the destination, the origin, and the route.

Parcel A's note fills three of them: the van, the parcel, and Riverside.

In Nibli KR, that note reads: carries, Van, Parcel A, Riverside.

The origin and the route are not written. The note simply doesn't state them.

Each place we leave out is recorded as not stated. That phrase, not stated, is the key to this lesson.

| Line | Picture / framing | Spoken emphasis → measured target |
|---|---|---|
| `v03b-places-01` | `places` · full illustration | Keep context readable. |
| `v03b-places-02` | `places` · full illustration | “the carrier” → `h-carrier`; “the cargo” → `h-cargo`; “the destination” → `h-destination`; “the origin” → `h-origin`; “the route” → `h-route` |
| `v03b-places-03` | `places` · full illustration | “the van” → `v-carrier`; “the parcel” → `v-cargo`; “and Riverside” → `v-destination` |
| `v03b-places-04` | `places` · full illustration | “that note reads” → `code` |
| `v03b-places-05` | `places` · full illustration | “The origin” → `v-origin`; “and the route” → `v-route` |
| `v03b-places-06` | `places` · full illustration | “recorded as not stated” → `footer` |

<a id="v03b-left-out"></a>
### Leave the destination out of a claim

Here is the playground. Parcel A's note is in the knowledge base, and its reading keeps the destination: Van carries Parcel A to Riverside.

We select Use reviewed encoding, so the note is ready for evaluation.

Suppose someone only wants to know whether the van carries Parcel A. The destination doesn't matter to them, so they leave it off.

In the separate claim field, they write carries, Van, Parcel A, and nothing more.

The result is FALSE.

That can feel wrong at first. Parcel A's note does say that the van carries it.

But in a claim, an empty destination means what it means anywhere else: not stated.

The explanation points at the gap. Nothing establishes a destination of underscore, the playground's mark for not stated.

Parcel A's note states Riverside. So the claim says the van carries Parcel A, destination not stated, and no note says that.

An empty place matches only another empty place. It is not a wildcard that accepts any value.

FALSE here means not derivable from our records. It doesn't mean the van left Parcel A behind.

| Line | Picture / framing | Spoken emphasis → measured target |
|---|---|---|
| `v03b-left-out-01` | `pg-01-a-review` · review | “Van carries Parcel A to Riverside” → `review-a` |
| `v03b-left-out-02` | `pg-01-a-review` · review | “Use reviewed encoding” → `review-action` |
| `v03b-left-out-03` | `pg-02-a-ready` · inputs | Keep context readable. |
| `v03b-left-out-04` | `pg-02-a-ready` · claim | “they write” → `claim-a-short` |
| `v03b-left-out-05` | `pg-03-a-short-false` · result | “FALSE” → `false` |
| `v03b-left-out-06` | `pg-03-a-short-false` · result | Keep context readable. |
| `v03b-left-out-07` | `pg-03-a-short-false` · proof | Keep context readable. |
| `v03b-left-out-08` | `pg-03-a-short-false` · proof | “a destination of underscore” → `why-gap` |
| `v03b-left-out-09` | `pg-03-a-short-false` · inputs | “states Riverside” → `kb-riverside` |
| `v03b-left-out-10` | `pg-03-a-short-false` · proof | Keep context readable. |
| `v03b-left-out-11` | `pg-03-a-short-false` · result | “not derivable” → `false` |

<a id="v03b-some"></a>
### Say some destination with a variable

If we mean to some destination, we have to write that.

Here we write dollar place: a variable, as in Lesson 4, a dollar sign with a name we choose.

In the claim, dollar place takes the destination position.

Now the claim says the van carries Parcel A to some destination.

The result is TRUE.

The explanation shows the destination that the note states: to Riverside. The origin and the route print as underscores, because they are not stated.

The variable found a value because Parcel A's note wrote one down.

| Line | Picture / framing | Spoken emphasis → measured target |
|---|---|---|
| `v03b-some-01` | `meaning` · full illustration | “to some destination” → `some` |
| `v03b-some-02` | `meaning` · full illustration | “dollar place” → `some-var` |
| `v03b-some-03` | `pg-04-a-variable-true` · claim | “dollar place” → `claim-var` |
| `v03b-some-04` | `pg-04-a-variable-true` · claim | Keep context readable. |
| `v03b-some-05` | `pg-04-a-variable-true` · proof | “TRUE” → `proof-true` |
| `v03b-some-06` | `pg-04-a-variable-true` · proof | “to Riverside” → `proof-dest`; “print as underscores” → `proof-gaps` |
| `v03b-some-07` | `pg-04-a-variable-true` · proof | Keep context readable. |

<a id="v03b-unstated"></a>
### A note with no destination

Parcel B was packed before anyone knew where it was going, so nobody wrote its destination down.

So its note says only that the van carries Parcel B.

We add that note and review it again before evaluating anything. Its reading has no destination at all.

The claim with the destination left out is TRUE for Parcel B.

The explanation shows it as to underscore: both the note and the claim leave the destination empty, so they match.

We could also write that underscore ourselves, as the last argument.

Writing it says exactly what leaving the place out says: the destination is not stated. Both forms make the same claim.

Now the claim with dollar place: the van carries Parcel B to some destination.

This time, the result is FALSE.

The variable needs a destination that a note actually states.

The engine tries the destinations it knows. Riverside is the only one on record, and no note sends Parcel B there.

A variable in a claim cannot recover a value that nobody wrote down.

So the same two claims give opposite results for our two parcels.

Parcel B's note leaves the destination empty, and Parcel A's note states one. That difference decides both results.

| Line | Picture / framing | Spoken emphasis → measured target |
|---|---|---|
| `v03b-unstated-01` | `van` · full illustration | “before anyone knew” → `b-dest` |
| `v03b-unstated-02` | `pg-05-b-review` · review | “the van carries Parcel B” → `review-b` |
| `v03b-unstated-03` | `pg-05-b-review` · review | “review it again” → `review-action` |
| `v03b-unstated-04` | `pg-06-b-short-true` · proof | “TRUE” → `proof-true` |
| `v03b-unstated-05` | `pg-06-b-short-true` · proof | “to underscore” → `proof-to-gap` |
| `v03b-unstated-06` | `underscore` · full illustration | “that underscore” → `underscore-mark` |
| `v03b-unstated-07` | `underscore` · full illustration | “the destination is not stated” → `footer` |
| `v03b-unstated-08` | `pg-07-b-variable-false` · claim | “dollar place” → `claim-var` |
| `v03b-unstated-09` | `pg-07-b-variable-false` · proof | “FALSE” → `proof-false` |
| `v03b-unstated-10` | `pg-07-b-variable-false` · proof | Keep context readable. |
| `v03b-unstated-11` | `pg-07-b-variable-false` · proof | “Riverside is the only one” → `why-riverside` |
| `v03b-unstated-12` | `pg-07-b-variable-false` · proof | Keep context readable. |
| `v03b-unstated-13` | `compare` · full illustration | “opposite results” → `results` |
| `v03b-unstated-14` | `compare` · full illustration | “leaves the destination empty” → `col-b-note`; “Parcel A's note states one” → `col-a-note` |

<a id="v03b-rule"></a>
### A rule that leaves a place out

Places matter inside rules too. The shop keeps a list of the parcels on the van, called On The Van.

Someone writes a rule for it: for every parcel, if the van carries that parcel, then the parcel is on that list.

The rule looks right. But its condition leaves the destination out.

An empty place in a rule means not stated, just as it does in a claim. So this rule speaks only about notes whose destination was not stated.

In the playground, the rule sits beside both notes in the knowledge base, and the encoding has been reviewed.

We evaluate the claim that Parcel A is on the van list. The van does carry Parcel A, so the shop expects it to be there.

The result is FALSE. Parcel A's note states Riverside, so the rule passes it by.

For Parcel B, the result is TRUE.

The proof cites the rule and Parcel B's note, whose destination prints as underscore, exactly as the rule's condition leaves it.

| Line | Picture / framing | Spoken emphasis → measured target |
|---|---|---|
| `v03b-rule-01` | `rule-broken` · full illustration | “On The Van” → `list` |
| `v03b-rule-02` | `rule-broken` · full illustration | “for every parcel” → `binder`; “if the van carries that parcel” → `condition`; “then the parcel is on that list” → `conclusion` |
| `v03b-rule-03` | `rule-broken` · full illustration | “leaves the destination out” → `gap` |
| `v03b-rule-04` | `rule-broken` · full illustration | “speaks only about notes” → `condition` |
| `v03b-rule-05` | `pg-08-broken-ready` · kb | “the rule sits beside” → `kb-broken` |
| `v03b-rule-06` | `pg-08-broken-ready` · claim | “Parcel A is on the van list” → `claim-on-a` |
| `v03b-rule-07` | `pg-09-broken-a-false` · result | “FALSE” → `false` |
| `v03b-rule-08` | `pg-10-broken-b-true` · proof | “TRUE” → `proof-true` |
| `v03b-rule-09` | `pg-10-broken-b-true` · proof | “cites the rule” → `citation`; “Parcel B's note” → `given-b` |

<a id="v03b-repair"></a>
### Repair the rule with a variable

The writer meant every parcel the van carries, wherever it goes. So we say that, with a variable for the destination.

The repaired rule reads: for every parcel and every destination, if the van carries that parcel there, then the parcel is on the list.

The only change is the variable in the destination position; the condition and the conclusion stay the same.

We try it in a fresh knowledge base, without the first rule, so nothing hides the result.

Parcel A is now on the list. The proof cites the repaired rule and A's note, with its destination, Riverside.

Parcel B is on the list as well.

Its note left the destination empty, and the rule's variable still matched it.

That is the difference to keep: a variable in a rule matches a stated value or an empty place. A variable in a claim needs a stated value.

In this same knowledge base, the claim that the van carries Parcel B to dollar place is still FALSE. The rule's variable reached Parcel B; the claim's variable does not.

One more detail: the repaired rule still leaves the origin and the route out. Those places still mean not stated, and our notes don't state them either.

| Line | Picture / framing | Spoken emphasis → measured target |
|---|---|---|
| `v03b-repair-01` | `rule-repaired` · full illustration | “a variable for the destination” → `c-place` |
| `v03b-repair-02` | `rule-repaired` · full illustration | “for every parcel and every destination” → `binder`; “if the van carries that parcel there” → `condition`; “then the parcel is on the list” → `conclusion` |
| `v03b-repair-03` | `rule-repaired` · full illustration | “the variable in the destination position” → `c-place` |
| `v03b-repair-04` | `pg-11-repaired-ready` · kb | “a fresh knowledge base” → `kb-repaired` |
| `v03b-repair-05` | `pg-12-repaired-a-true` · proof | “cites the repaired rule” → `citation`; “A's note” → `given-a` |
| `v03b-repair-06` | `pg-13-repaired-b-true` · proof | “on the list as well” → `proof-true` |
| `v03b-repair-07` | `pg-13-repaired-b-true` · proof | “left the destination empty” → `given-b` |
| `v03b-repair-08` | `rule-repaired` · full illustration | “a variable in a rule” → `rule-reading`; “A variable in a claim” → `claim-reading` |
| `v03b-repair-09` | `pg-14-repaired-b-claim-false` · result | “still FALSE” → `false` |
| `v03b-repair-10` | `places` · full illustration | “the origin” → `v-origin`; “and the route” → `v-route` |

<a id="v03b-empty-note"></a>
### A note with no arguments

A note can even leave every place empty. Written with empty parentheses, carries says that something carried something, and names no one.

It supports exactly one claim: carries with empty parentheses. A claim that names a carrier is FALSE, and so is a claim with a variable, because no place in the note is stated.

| Line | Picture / framing | Spoken emphasis → measured target |
|---|---|---|
| `v03b-empty-note-01` | `no-args` · full illustration | “empty parentheses” → `note` |
| `v03b-empty-note-02` | `no-args` · full illustration | “exactly one claim” → `c1`; “names a carrier” → `c2-v`; “a claim with a variable” → `c3-v` |

<a id="v03b-variation"></a>
### The same idea in another note

The same idea works with any predicate. A delivery note says that Noor receives Parcel C from Mira.

The places of receives are the recipient, the gift, and the donor.

The claim that Noor receives Parcel C, with the donor left out, is FALSE. The note states Mira.

With dollar sender in that place, the claim is TRUE, because the note states a donor.

| Line | Picture / framing | Spoken emphasis → measured target |
|---|---|---|
| `v03b-variation-01` | `receives` · full illustration | “Noor receives Parcel C from Mira” → `title` |
| `v03b-variation-02` | `receives` · full illustration | “the recipient” → `h-recipient`; “the gift” → `h-gift`; “and the donor” → `h-donor` |
| `v03b-variation-03` | `receives` · full illustration | “the donor left out” → `c1`; “is FALSE” → `c1-v` |
| `v03b-variation-04` | `receives` · full illustration | “dollar sender” → `sender`; “the claim is TRUE” → `c2-v` |

<a id="v03b-closing"></a>
### What an empty place means

Here is what we found.

An empty place means not stated, and it matches only another empty place.

To mean some value, write a variable. In a claim, a variable needs a stated value.

In a rule, a variable matches a stated value or an empty place. A rule that leaves a place out speaks only about notes that left it out too.

Saying exactly what we mean is part of the symbolic foundation of this course: the engine checks exactly what we write.

Next, we'll join claims with and, or, and not.

| Line | Picture / framing | Spoken emphasis → measured target |
|---|---|---|
| `v03b-closing-01` | `closing` · full illustration | Keep context readable. |
| `v03b-closing-02` | `closing` · full illustration | “An empty place means not stated” → `one` |
| `v03b-closing-03` | `closing` · full illustration | “In a claim” → `two` |
| `v03b-closing-04` | `closing` · full illustration | “In a rule” → `three` |
| `v03b-closing-05` | `closing` · full illustration | Keep context readable. |
| `v03b-closing-06` | `closing` · full illustration | “and, or, and not” → `next` |

<a id="v03b-short-story"></a>
### Standalone Short: Blank Is Not Any

A shop's van carries Parcel A to Riverside, and the driver's log says exactly that.

Someone leaves the destination off a claim, because they only want to know whether the van carries Parcel A.

The result is FALSE.

In this engine, an empty place means not stated. It doesn't mean any destination.

The note says Riverside, so a claim with its destination not stated matches no note.

Write a variable, dollar place, in that position when you mean to some destination.

Now the claim is TRUE, because the note states a destination: Riverside.

Blank is not any. Leave a place empty only when you mean not stated, and write a variable when you mean some value.

| Line | Picture / framing | Spoken emphasis → measured target |
|---|---|---|
| `v03b-short-story-01` | `short-van` · full illustration | “to Riverside” → `detail` |
| `v03b-short-story-02` | `pg-02-a-ready` · claim | “leaves the destination off” → `claim-a-short` |
| `v03b-short-story-03` | `pg-03-a-short-false` · proof | “FALSE” → `proof-false` |
| `v03b-short-story-04` | `pg-03-a-short-false` · proof | “an empty place means not stated” → `why-gap` |
| `v03b-short-story-05` | `short-van` · full illustration | “The note says Riverside” → `detail` |
| `v03b-short-story-06` | `pg-04-a-variable-true` · claim | “dollar place” → `claim-var` |
| `v03b-short-story-07` | `pg-04-a-variable-true` · short-proof | “TRUE” → `true` |
| `v03b-short-story-08` | `short-close` · full illustration | “Blank is not any” → `label` |

## Source receipts and representation limits

Public technical source revision: `1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d`.
No retired Lojban syntax or proposed schema declarations are taught.

| Receipt | Public source | Supports |
|---|---|---|
| R01 | [Language contract](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/NIBLI_KR.md), §3 term table, §5 and §14.3 | `_` or an omitted place is the value `Unspecified`; "an omitted place is an explicit `Unspecified` value, not a wildcard"; `pred()` leaves every place unspecified. |
| R02 | [Grammar](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/nibli-kr/src/nibli_kr.pest) and [compiler padding](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/nibli-semantics/src/semantic/compile.rs) | Omitted places are padded with `Unspecified` up to the predicate's arity; `_` is the explicit spelling; named arguments such as `destination:` fill the same place. |
| R03 | [Committed predicates](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/nibli-lexicon/src/corpus/predicates.rs) | `carries(carrier, cargo, destination, origin, route)` with the curated template "{x1} carries {x2} to {x3} from {x4} via {x5}"; `receives(recipient, gift, donor)`; `member(member, set)`. |
| R04 | [Reasoner unification](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/nibli-reason/src/kb.rs) and [witness domain](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/nibli-reason/src/domain.rs) | An unspecified place matches only an unspecified place; a claim variable never takes the unspecified value; a rule's pattern variable binds whatever the matching note holds, including an unspecified place. |
| R05 | [Verdict contract](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/README.md) and [playground guide](https://github.com/dhilipsiva/nibli/blob/1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d/mdbook/src/user/playground.md) | FALSE is not derivable, not proof of the negation; separate premises and claim; review before evaluation. |

The rule-variable behaviour is pinned by no engine test; it is shown here by the
course fixtures, with the broken and repaired rules in separate sessions. The
knowledge bases contain no `=` (O-14), the rule reads only asserted `carries`
facts (O-12), and nothing else reads `member` (O-16).

The local playground bundle prints names in lowercase ("parcela") and every
empty place as `_`, including in the proof row ("van carries parcelb to _ from _
via _"). The narration uses that underscore as the playground's mark for "not
stated". Two explanations need care, and no browser wording is hand-replaced:

- For B's claim with `$place`, the explanation reads "Nothing known establishes
  that carries.destination(riverside)." The engine tried Riverside, the only
  stated destination (O-08). The narration explains this instead of hiding it.
- For A's claim under the broken rule, the explanation names an internal term,
  `#3(parcela)`. That shot frames the claim and verdict only.

`carries()` is explained in both host and browser as a raw "structural proof", so
the no-argument note appears on a card backed by the fixture, not as a capture.
The `receives` variation is also a card. `OnTheVan` is a list name the lesson
chooses; it supplies no loading or dispatch semantics.

## Current coverage mapping

| Curriculum obligation | Main passage / evidence |
|---|---|
| CH02.03 a · omitted arguments · T | places and left-out: A's note fills three of five places; the claim with the destination left out is FALSE. |
| CH02.03 b · a rule without a place misses facts that fill it; the repair binds the place to a variable · T | rule and repair: the broken rule misses A; `$place` reaches A and B. |
| CH05.08 a · observative · T | empty-note: `carries()` names no participant. |
| CH05.08 b · explicit predicates · T | places: each filled place is an explicit participant. |
| CH05.08 c · a record with no arguments supports no claim that fills a place · T | empty-note: `carries()` supports only `carries()`; `carries(Van)` and `carries($who)` are FALSE. |
| CH09.10 a · missing places · T | left-out and unstated: the actual missing-place behaviour, not a wildcard. |
| CH09.10 b · broken rule and repair in separate sessions · D | repair: "a fresh knowledge base, without the first rule"; separate fixture sessions. |
| APP-A.01 y · omitted places and the literal unspecified term · T | unstated: writing `_` says the same as leaving the place out (fixture `parcel-underscore`). |
| APP-A.01 53 · the empty value prints differently by view · R | left-out and some: the playground prints `_`; the reference card carries the other spellings. |

Coverage family IDs, owners and tiers are retained. The Short reinforces "blank
is not any" with its own one-parcel setup; it is not a substitute for any
main-lesson obligation. Document and media checks do not establish beginner
comprehension. The owner reviewed the recorded cuts. Feedback from a learner remains open.

## Companion reference

The van's log:

```text
carries(Van, ParcelA, Riverside).
carries(Van, ParcelB).
```

In the separate claim field, `carries(Van, ParcelA).` is FALSE and
`carries(Van, ParcelA, $place).` is TRUE. For Parcel B, `carries(Van, ParcelB).`
is TRUE and `carries(Van, ParcelB, $place).` is FALSE. `carries(Van, ParcelB, _).`
says the same as leaving the destination out.

The rule that leaves the destination out, and its repair, each in its own fresh
knowledge base with both notes:

```text
all $p: carries(Van, $p) -> member($p, OnTheVan).
all $p, $place: carries(Van, $p, $place) -> member($p, OnTheVan).
```

With the first rule, `member(ParcelA, OnTheVan).` is FALSE and
`member(ParcelB, OnTheVan).` is TRUE. With the second, both are TRUE, while
`carries(Van, ParcelB, $place).` stays FALSE. The repaired rule still leaves the
origin and route out, so it would miss a note that states an origin. The host
interface puts `? ` before a claim; that prefix is not part of the browser input.

## Evidence and reproducibility

[Parcel fixture notes](../../../nibli/book/editorial/youtube-course/fixtures/V03b/parcel-notes.md)
link the sessions, expectations and both-profile captures. Expectations were
saved before the fixture run; two text expectations corrected after it are
disclosed with both hashes. The historical engineering fixtures for V03b are
preserved unchanged.

`build/playground/receipt.json` records real browser checks, build hashes, source
text and measured screenshot targets. Each measurement binds exact PNG bytes;
no highlight rectangle is estimated from an image. Authored SVG targets bind
exact text elements. The native renderer applies camera transforms and checks
highlight clipping and caption collisions on every active frame.

Rebuild with the pinned Vidni Nix environment, after restoring the scripts in
the recipe archive:

```sh
python3 build/run_fixtures.py
node build/capture_playground.mjs
python3 build/author.py
VIDNI_ASSISTANT=1 vidni validate .
VIDNI_ASSISTANT=1 vidni cues propose . --voice draft
VIDNI_ASSISTANT=1 vidni cues preview . --voice draft
```

Run the generation scripts only before owner revisions, or reconcile those
revisions into the recipe first. Never overwrite later edits or recordings by
blindly replaying a writing-stage generator. The renderer owns generated locks.

<a id="synthetic-review"></a>
## Synthetic review delivery — 2026-11-21

| Cut | Review video | Runtime | Captions |
|---|---|---|---|
| Main · 1920×1080 | [Watch the main review](build/cues/full/long-draft.review.mp4) | 8:01.548 | [SRT](build/cues/full/long-draft.review.en.srt) · [VTT](build/cues/full/long-draft.review.en.vtt) |
| Short · 1080×1920 | [Watch the Short review](build/cues/full/short-draft.review.mp4) | 0:45.604 | [SRT](build/cues/full/short-draft.review.en.srt) · [VTT](build/cues/full/short-draft.review.en.vtt) |

Both videos visibly say **REVIEW COPY — HIGHLIGHT TIMING UNVERIFIED**. They use the
synthetic Piper voice and are diagnostic previews, not final exports. The main has
1,268 scripted words and the Short 116.

**Measured main chapters, synthetic voice** ([text file](build/cues/full/long-draft.review.chapters.txt)):

```text
00:00 The van and its log
00:42 Five places in one note
01:18 Leave the destination out of a claim
02:32 Say some destination with a variable
03:07 A note with no destination
04:27 A rule that leaves a place out
05:27 Repair the rule with a variable
06:41 A note with no arguments
07:02 The same idea in another note
07:26 What an empty place means
```

**Highlights.** All 87 main and 8 Short highlights have advisory intervals
from the pinned token alignment of the exact synthetic clips; none is verified.
16 phrases use recorded recognition substitutions, listed in
`build/prepare_timings.py` (for example “Bancary's” for “Van carries”). A line's
opening phrase starts with the line, because a token time lags the onset. Every
highlight holds for at least three seconds with no scene or camera cutoff.

An independent check transcribed each review video's own audio with word timing
and matched every cued phrase near its highlight
([main](build/review/independent/long-timing.txt) ·
[Short](build/review/independent/short-timing.txt)). Every phrase is heard at its
highlight. Starts fall between 0.9 seconds before and 0.1 seconds after the
transcribed word onset. Of the two after it, `v03b-van-01` starts with its line,
0.24 seconds before the first word in the loudness envelope, and `v03b-rule-06`
starts at the onset of “Parcel”. A frame of every highlight was
inspected: each outline sits on the words being spoken. Outlines around code
tokens such as `$place` touch the adjacent bracket, as in Lesson 4.

**Media.** The [media checks](build/review/media-checks.json) pass full decoding,
exact MP4 hashes, H.264 at 30 fps, AAC stereo at 48 kHz and chapters. Main/Short
audio measures -14.11/-14.11 LUFS and
-1.77/-1.99 dBTP. The 122/13 caption cues are
ordered and stay below 20 characters per second (maxima
18.22/17.84).

**Other checks.** The [speech check](build/hear.log) reports: 84 heard as scripted, 0 worth a listen (below 0.9), 0 with nothing to hear, 0 with no audio.
The course originality screen finds no shared 12-word window and no 6-word window
against the manuscript ([log](build/narration-originality.log)). The parcel
fixtures pass 46 checks on both profiles; the bundled playground passes
10 browser checks across 14 captures. `vidni validate` passes for the
assistant session.

**Revisions made while producing these copies.**

- Verdicts on a line followed by a proof view are outlined on the proof row's
  badge, so the camera does not move while the highlight holds; a moving camera
  slid the result badge under the next caption.
- Lines whose highlighted phrase came last were reordered or completed so the
  three-second hold fits inside the line, without added pauses.
- The Short was extended to 45.6 seconds; its note line uses its own
  card, because the vertical camera could not reach the knowledge base in time.
- The explanation outlines measure `carries.destination(…)` as a whole, and
  `[given]` rows are measured without their trailing space.

| Cut | SHA-256 |
|---|---|
| Main | `491d25ff56eddb3ac0c485f1e51f6bc6249630431a47e6fc7a9d50730ecf56f4` |
| Short | `bfad205a9d97eac2aa568a4ff0b5179af54c9addef6f14734005ed9330edeae3` |

No ratification, recording, cue verification, release approval, upload or
posting was performed.

**Next.** The owner watches both review videos and either asks for changes or
ratifies both cuts (`vidni ratify`) and records the lines (`vidni record`). The
recorded-voice timing, review copies, the owner's confirmation of the highlights,
the final build and the publishing copy then follow Lesson 4's path.

<a id="recorded-final"></a>
## Final cuts — 2026-11-21

After watching the recorded reviews, the owner wrote “I reviewed them. Let's make the final cuts”. Vidni recorded that statement against the two reviewed video hashes and verified the existing intervals for the 87 main and eight Short highlights. The final Short retains the reviewed 44.002-second pace. [Owner statement](build/review/recorded-voice/owner-confirmation.txt) · [Cue confirmation](cues.lock)

| Final video | Runtime | Captions |
|---|---|---|
| [Main master · 1920×1080](out/long.mp4) | 7:42.482 | [English SRT](out/long.en.srt) · [English VTT](out/long.en.vtt) |
| [Main with captions on screen · 1920×1080](out/long.captioned.mp4) | 7:42.482 | Burned in |
| [Blank Is Not Any · 1080×1920](out/short.mp4) | 0:44.002 | Burned in · [English SRT](out/short.en.srt) · [English VTT](out/short.en.vtt) |

Both main files contain ten chapters. Vidni places their marks at the picture change between sections. Four starts fall one second earlier than in the review-stage list. The YouTube description uses the timestamps embedded in the final MP4s. [Chapter file](out/long.chapters.txt) · [Publishing and sharing copy](out/publishing-copy.txt)

All three exports passed Vidni’s final media checks at 30 fps with H.264 video and 48 kHz stereo AAC. The two main files measure −14.09 LUFS and −2.06 dBTP. The Short measures −14.12 LUFS and −2.08 dBTP. Decoding recovered the exact audio from the owner-reviewed copies. All four caption sidecars match the reviewed text and timing byte for byte.

The final frame checks covered every highlight at its measured position and compared its appearance and disappearance with the reviewed cut. A scan across every encoded frame found the review label absent in all three exports. The two shorter main holds end at the same scene and cut boundaries described in the recorded review. [Final verification and file hashes](build/review/recorded-final/final-checks.json) · [Native build log](build/review/recorded-final/final-build.log)

<a id="publishing-copy"></a>
## Publishing and sharing copy

The main runs 7:42.482 and the Short runs 0:44.002. The Short description and all seven sharing messages link to the full lesson in its course playlist. [Watch Lesson 5 on YouTube](https://www.youtube.com/watch?v=VB4imPiXErs&list=PLAQKTXMK9CyY&index=1)

### Main YouTube title

```text
The Place You Leave Empty | Neuro-Symbolic Lesson 5
```

### Main YouTube description

```text
At our fictional parcel shop, the driver has written “Riverside” beside Parcel A. For Parcel B, the log says only that the van carries it. Those two notes are enough to show what an empty argument means in Nibli KR.

In Neuro-Symbolic Lesson 5, we evaluate two claims about each parcel. Leaving the destination empty means “destination not stated.” Writing $place means “some stated destination.” For Parcel A the results are FALSE and TRUE. For Parcel B they’re the other way around. Each verdict tells us what the shop’s records support.

We then write a rule for listing the parcels on the van. The first version misses Parcel A. We trace that result to the empty destination in the rule and change it to $place. The rule now reaches both parcels, because a variable in a rule can also match an empty place. We finish with a gift record that names the recipient, the gift and the donor.

Chapters
0:00 The van and its log
0:40 Five places in one note
1:16 Leave the destination out of a claim
2:27 Say some destination with a variable
3:00 A note with no destination
4:13 A rule that leaves a place out
5:12 Repair the rule with a variable
6:24 A note with no arguments
6:45 The same idea in another note
7:08 What an empty place means

Try the claims in the Nibli playground
https://dhilipsiva.dev/nibli-playground/

Previous lesson · Writing Rules and Evaluating Claims
https://www.youtube.com/watch?v=GgVYSi_rROQ&list=PLAQKTXMK9CyY&index=1
```

### YouTube Short title

```text
Blank Is Not Any | Neuro-Symbolic Lesson 5
```

### YouTube Short description

```text
The van carries Parcel A to Riverside. Leave the destination empty in the claim and the result is FALSE. Write $place there and the claim becomes TRUE, because Riverside is a destination the driver actually recorded.

This 44-second example uses one parcel. The full lesson adds a second parcel and tests a rule against both.
https://www.youtube.com/watch?v=VB4imPiXErs&list=PLAQKTXMK9CyY&index=1

#Shorts #SymbolicReasoning
```

### LinkedIn link post

```text
I wrote a rule to list every parcel on a van. It missed the one with the most complete record.

The driver had entered Riverside for Parcel A and left Parcel B’s destination empty. I’d also left the destination empty in my rule, so only B matched. Replacing that one argument with a variable put both parcels on the list.

The rule’s variable can match the empty place in B’s note. A claim that B has some destination still needs a value in the record. In Neuro-Symbolic Lesson 5, I trace both results in the Nibli playground.

https://www.youtube.com/watch?v=VB4imPiXErs&list=PLAQKTXMK9CyY&index=1
```

### Facebook link post

```text
There are two parcels on the shop’s van today. The driver wrote “Riverside” beside Parcel A and left the space beside Parcel B empty.

In Lesson 5, I use those two notes to show how a small change in wording changes what a claim says. You can follow the story from the driver’s log all the way to the list of parcels on the van.

Watch The Place You Leave Empty (7:42)
https://www.youtube.com/watch?v=VB4imPiXErs&list=PLAQKTXMK9CyY&index=1
```

### X.com link post

```text
The log says Parcel A is going to Riverside. Leave its destination empty in a Nibli claim and the result is FALSE. Write $place there and Riverside makes it TRUE. I trace both claims in Neuro-Symbolic Lesson 5. https://www.youtube.com/watch?v=VB4imPiXErs&list=PLAQKTXMK9CyY&index=1
```

### Threads link post

```text
Parcel B makes it onto the van list even though nobody wrote down where it’s going.

The rule can match that empty place. A claim that B is going to some destination still needs the log to name one. I walk through the two results side by side in Neuro-Symbolic Lesson 5.

https://www.youtube.com/watch?v=VB4imPiXErs&list=PLAQKTXMK9CyY&index=1
```

### Instagram link post

```text
Parcel A → Riverside
Parcel B → destination left empty

Same van, two different log entries. In the playground, the TRUE and FALSE results switch places when we move from A to B. Follow the highlighted destination field to see exactly where the claims differ.

The Place You Leave Empty · Neuro-Symbolic Lesson 5
https://www.youtube.com/watch?v=VB4imPiXErs&list=PLAQKTXMK9CyY&index=1

#SymbolicReasoning #KnowledgeRepresentation
```

### WhatsApp Status caption

```text
Two parcels, one missing destination. My 7:42 lesson follows what the van’s log can tell us about each one.
https://www.youtube.com/watch?v=VB4imPiXErs&list=PLAQKTXMK9CyY&index=1
```

### Instagram Reels caption

```text
One edit takes Parcel A’s claim from FALSE to TRUE. Write $place in the destination field and Riverside supplies the value. The full lesson follows Parcel B too.
https://www.youtube.com/watch?v=VB4imPiXErs&list=PLAQKTXMK9CyY&index=1
#SymbolicReasoning
```

<a id="recorded-voice-review"></a>
## Recorded-voice review — 2026-11-21

| Cut | Review video | Runtime | Captions |
|---|---|---|---|
| Neuro-Symbolic Lesson 5 · The Place You Leave Empty | [Watch the main](build/cues/full/long-takes.review.mp4) | 7:42.482 | [SRT](build/cues/full/long-takes.review.en.srt) · [VTT](build/cues/full/long-takes.review.en.vtt) |
| Blank Is Not Any | [Watch the Short](build/cues/full/short-takes.review.mp4) | 0:44.002 | [SRT](build/cues/full/short-takes.review.en.srt) · [VTT](build/cues/full/short-takes.review.en.vtt) |

Vidni lists 76 current main takes and eight current Short takes across two
recording sessions. Its speech check matched all 84 lines, with a lowest score
of 0.95. Both review videos use the ratified script and carry the review label.
The Short runs 0.998 seconds below the 45-second course floor at the recorded
pace. Its length is open for the owner's decision. [Speech check](build/review/recorded-voice/hear.log) · [Take measurements](build/review/recorded-voice/take-metrics.json)

All 95 highlight timings are tied to the recorded takes. The outline appeared
at its measured position for every sampled start, midpoint and end, including
holds that continued into another line. Across the two MP4s, 93 highlights
last at least three seconds. Two main-lesson highlights cover the full spoken
phrase and end when their targets leave the picture.

| Main time | Spoken phrase | Visible in the encoded video |
|---|---|---|
| 6:00.50 | “A variable in a claim” | 2.90 s, until the playground replaces the teaching card |
| 7:39.67 | “and, or, and not” | 2.80 s, through the last encoded frame |

The independent check matched each kept take and cued phrase to the decoded
MP4 audio within 0.32 ms of its position on the timeline. All 345 sampled
outlines matched their measured frame coordinates. A separate transcription of
each complete video also picked up the highlighted phrases. Whisper sometimes
spells Riverside as “reverse side” and writes the preposition “to” as “2”.
[Main audio and frame checks](build/review/recorded-voice/independent/long-encoded.json) · [Short audio and frame checks](build/review/recorded-voice/independent/short-encoded.json) · [Recorded alignment choices](build/review/recorded-voice/recognition-substitutions.json)

Both MP4s passed full decoding at 30 fps with 48 kHz stereo AAC. The main has
122 caption cues, ten chapter starts and integrated loudness of −14.09 LUFS.
The Short has 13 caption cues and measures −14.12 LUFS. Caption reading
speeds stay below 20 characters per second. [Media measurements](build/review/recorded-voice/media-checks.json) · [Recorded chapter times](build/cues/full/long-takes.review.chapters.txt)

| Reviewed file | SHA-256 |
|---|---|
| Main | `64751d5e18158f61542ddef6862dad0fa9945901896943a93404c5842b18a567` |
| Short | `c598d9e2278803af63d6fd90e508c0b177ada502603540913e3af44817c17057` |

After reviewing both files, the owner requested the final cuts. Vidni recorded that decision against the video hashes above. [Owner's statement](build/review/recorded-voice/owner-confirmation.txt)

<a id="production-recipes"></a>
## Archived production recipes

The recorded review uses the ratified project and kept takes. Inside the pinned
Vidni development shell, the commands below rebuild its proposed timings,
review MP4s and frame checks. The alignment choices belong to these exact takes.

```sh
export VIDNI_ASSISTANT=1 V03B_VOICE=takes VIDNI_VOICES="$VIDNI_PINNED_VOICES"
project=examples/nibli-v03b-empty-places
review="$project/build/review/recorded-voice"
./target/release/vidni cues propose "$project" --voice takes
cargo build --offline --manifest-path "$project/build/native/Cargo.toml" --target-dir target
./target/debug/vidni-v03b-audit dump takes
python3 "$project/build/align_dtw.py"
python3 "$project/build/prepare_timings.py"
./target/debug/vidni-v03b-audit apply takes
./target/release/vidni cues preview "$project" --voice takes
./target/debug/recorded-review-geometry
python3 "$project/build/check_delivery.py"
for cut in long short; do
    python3 "$review/check_encoded.py" "$cut"
    whisper-cli -m "$VIDNI_WHISPER_MODEL" -f "$review/independent/$cut-decoded.wav" -ojf -ng -nfa -t 5 -dtw base.en -of "$review/independent/$cut-mux-dtw"
    python3 "$project/build/review/independent/compare.py" "$project/build/cues/full/$cut-takes.review.json" "$review/independent/$cut-mux-dtw.json" > "$review/independent/$cut-timing.txt"
done
```

`build/` is ignored by Git, so every helper is archived here. Restore each block to
its named path inside this project, then run from the Vidni repository inside the
pinned Nix shell, with `VIDNI_ASSISTANT=1` and `VIDNI_VOICES="$VIDNI_PINNED_VOICES"`:

```sh
python3 examples/nibli-v03b-empty-places/build/run_fixtures.py
node examples/nibli-v03b-empty-places/build/capture_playground.mjs
python3 examples/nibli-v03b-empty-places/build/author.py
node examples/nibli-v03b-empty-places/build/check_art.mjs
./target/release/vidni validate examples/nibli-v03b-empty-places
./target/release/vidni cues propose examples/nibli-v03b-empty-places --voice draft
cargo build --offline --manifest-path examples/nibli-v03b-empty-places/build/native/Cargo.toml --target-dir target
./target/debug/vidni-v03b-audit dump
python3 examples/nibli-v03b-empty-places/build/align_dtw.py
python3 examples/nibli-v03b-empty-places/build/prepare_timings.py
./target/debug/vidni-v03b-audit apply
./target/debug/vidni-v03b-audit frames
./target/release/vidni cues preview examples/nibli-v03b-empty-places --voice draft
python3 examples/nibli-v03b-empty-places/build/check_delivery.py
./target/release/vidni hear examples/nibli-v03b-empty-places --draft
python3 examples/nibli-v03b-empty-places/build/finalize_notes.py
```

The independent check uses `build/review/independent/compare.py`, `frames.py` and
`envelope.py` on each review video's own audio and frames. Run the generation
scripts only before owner revisions, or reconcile those revisions first.

<details>
<summary>build/run_fixtures.py</summary>

````python
import hashlib, importlib.util, json, os, subprocess, sys
from pathlib import Path
sys.dont_write_bytecode=True
root=Path('/home/dhilipsiva/projects/dhilipsiva')
engine=root/'nibli'; course=engine/'book/editorial/youtube-course'; folder=course/'fixtures/V03b'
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
        run=subprocess.run([prior['loader'],'--library-path',prior['library_path'],str(engine/'target/debug/nibli-host')],input=p.read_text()+':quit\n',text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,cwd=engine,env=env,timeout=300)
        start=run.stdout.find('nibli> ');out=run.stdout[start:] if start>=0 else run.stdout
        p.with_suffix('.'+profile+'.txt').write_text(out)
        found=m.blocks(out,'nibli> ');problems=m.check(expect,found,profile)
        if run.returncode: problems.append('host exited '+str(run.returncode))
        facts=[b['text'] for b in found if b['input']==':facts']
        if facts and (len(facts)!=2 or facts[0]!=facts[1]): problems.append('repeated evaluation changed the assertion listing')
        results.append({'session':name,'profile':profile,'expectations':len(expect['expect']),'repeated_facts_unchanged':not facts or facts[0]==facts[1],'problems':problems})
        print(name,profile,'PASS' if not problems else problems,flush=True)
result={'date':'2026-11-20','engine':m.engine_identity(engine),'binary_execution':'Existing unchanged host and component, using installed compatible Nix glibc loader; not freshly rebuilt.','loader':prior['loader'],'library_path':prior['library_path'],'expectations_written_before_fixture_execution':True,'planning_probes_preceded_fixture_authoring':True,'profiles':{'materialization':['off','on'],'existential_import':False,'depth':10},'results':results,'checks':sum(x['expectations'] for x in results),'all_passed':all(not x['problems'] for x in results)}
(folder/'parcel-results.json').write_text(json.dumps(result,indent=2)+'\n')
assert result['all_passed'],result
print('PASS',result['checks'],'expectations across both profiles')
````

</details>

<details>
<summary>build/capture_playground.mjs</summary>

````javascript
// Capture the real bundled Dioxus/WASM playground. No engine or result mocks.
import assert from 'node:assert/strict';
import {chromium} from '/home/dhilipsiva/projects/dhilipsiva/nibli-learn/node_modules/playwright/index.mjs';
import {createServer} from 'node:http';
import {readFile,writeFile,mkdir} from 'node:fs/promises';
import {extname,resolve} from 'node:path';
import {createHash} from 'node:crypto';
const project='/home/dhilipsiva/projects/dhilipsiva/vidni/examples/nibli-v03b-empty-places';
const site='/home/dhilipsiva/projects/dhilipsiva/dhilipsiva.dev/public';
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
const noteA='carries(Van, ParcelA, Riverside).';const noteB='carries(Van, ParcelB).';
const broken='all $p: carries(Van, $p) -> member($p, OnTheVan).';const repaired='all $p, $place: carries(Van, $p, $place) -> member($p, OnTheVan).';
const shortA='carries(Van, ParcelA).';const someA='carries(Van, ParcelA, $place).';const shortB='carries(Van, ParcelB).';const someB='carries(Van, ParcelB, $place).';
const onA='member(ParcelA, OnTheVan).';const onB='member(ParcelB, OnTheVan).';
const both=noteA+'\n'+noteB;
assert.ok(process.env.FONTCONFIG_FILE,'Run in the pinned Vidni Nix shell');
const fontconfigSha256=createHash('sha256').update(await readFile(process.env.FONTCONFIG_FILE)).digest('hex');
const blockedOrigins=new Set();
const checks=[];const captures=[];const pageErrors=[];let page;
const kr=async()=>{await page.locator('button.tab').filter({hasText:/nibli kr/i}).first().click();};
const back=async()=>{await page.locator('button.tab').filter({hasText:/back-translation/i}).first().click();};
async function fresh(kb,claim=shortA){
 if(page)await page.close();
 page=await browser.newPage({viewport:{width:1280,height:720},deviceScaleFactor:3,reducedMotion:'reduce'});page.setDefaultTimeout(10000);page.on('pageerror',e=>pageErrors.push(String(e)));
 await page.route('**/*',async route=>{const origin=new URL(route.request().url()).origin;if(origin===new URL(url).origin)await route.continue();else{blockedOrigins.add(origin);await route.abort();}});
 await page.goto(url,{waitUntil:'domcontentloaded'});await page.locator('#query-input').waitFor();await page.waitForFunction(()=>{const e=document.querySelector('.main-row .col-tabs');return e&&getComputedStyle(e).borderTopLeftRadius!=='0px'&&[...document.querySelectorAll('link[rel=stylesheet]')].length>=2&&[...document.querySelectorAll('link[rel=stylesheet]')].every(l=>l.sheet);});await page.evaluate(()=>document.fonts.ready);await page.locator('.source-input').fill('');await kr();await page.locator('#kb-kr-editor').fill(kb);await page.locator('#query-input').fill(claim);
}
async function approve(){await back();await page.getByRole('button',{name:'Use reviewed encoding',exact:true}).click();}
async function query(q,want){let previous=await page.locator('#output-log .output-entry').count();if(await page.locator('#query-input').inputValue()!==q){await page.locator('#query-input').fill(q);await page.waitForFunction(()=>document.querySelectorAll('#output-log .output-entry').length===0);previous=0;}await page.locator('#query-input').press('Enter');await page.waitForFunction(n=>document.querySelectorAll('#output-log .output-entry').length===n,previous+1);const row=page.locator('#output-log .output-entry').last();await row.waitFor();assert.equal((await row.locator('.output-result').innerText()).trim(),want);assert.equal((await row.locator('.output-input').innerText()).trim(),q);return await row.innerText();}
async function shot(name){
 if(name.includes('false')){const row=page.locator('.proof-tree > .proof-node > .proof-row[aria-expanded="true"]').first();if(await row.count())await row.click();assert.notEqual(await page.locator('.proof-tree > .proof-node > .proof-row').first().getAttribute('aria-expanded'),'true');}
 await page.mouse.move(0,0);
 await page.evaluate(()=>document.activeElement?.blur());
 await page.evaluate(async()=>{await document.fonts.ready;await Promise.all(document.getAnimations().map(a=>a.finished.catch(()=>{}))); await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r)));});
 const regions={workspace:'.app-shell',header:'.app-header',custom:'.app-header__examples',kb:'.main-row .col-tabs', 'kb-tabs':'.main-row .tab-bar','kb-code':'#kb-kr-highlight',claim:'.query-row .col-tabs','claim-tabs':'.query-row .tab-bar','claim-field':'.query-bar','claim-code':'#query-input-hl',proof:'.main-row .col-proof','proof-content':'.proof-tree-container',log:'.output-log-container',history:'#output-log',result:'#output-log .output-entry:last-child',profile:'.output-profile',review:'.back-translation',status:'.kb-status-bar'};
 const scopes={'kb-text':'#kb-kr-highlight','claim-text':'#query-input-hl',result:'#output-log .output-entry:last-child',history:'#output-log','proof-line':'.proof-tree > .proof-node > .proof-row > .proof-label','proof-verdict':'.proof-tree > .proof-node > .proof-row','proof-all':'.proof-tree','why':'.proof-why-text','review-text':'.back-translation',status:'.kb-status-bar',error:'.translate-error'};
 const terms=[noteA,noteB,broken,repaired,shortA,someA,shortB,someB,onA,onB,'Van carries ParcelA to Riverside','Van carries ParcelB','to Riverside','Riverside','to _ from _ via _','carries.destination(_)','carries.destination(riverside)','There exists X such that','from _ via _','from _','via _','to _','ParcelA','ParcelB','OnTheVan','$place','all $p:','all $p, $place:','$p','carries','member','TRUE','FALSE','[given]','Use reviewed encoding','1 asserted','2 asserted','3 asserted'];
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

  function ranges(e,start,end){
   let offset=0;const boxes=[];const walker=document.createTreeWalker(e,NodeFilter.SHOW_TEXT);
   while(walker.nextNode()){const n=walker.currentNode,lo=Math.max(0,start-offset),hi=Math.min(n.length,end-offset);if(lo<hi){const r=document.createRange();r.setStart(n,lo);r.setEnd(n,hi);boxes.push(...[...r.getClientRects()].filter(b=>b.width>0&&b.height>0).map(rect));}offset+=n.length;}
   return boxes;
  }
  for(const e of document.querySelectorAll('.proof-label')){
   if(!visible(e))continue;const t=e.textContent;
   if(t.includes('[by recorded source')){
    targets['derived-conclusion']=ranges(e,0,t.indexOf('[by recorded source'));
    targets['rule-citation']=ranges(e,t.indexOf('[by recorded source'),t.length);
    targets['derived-row']=[rect(e.getBoundingClientRect())];
   }
   if(t.includes('[given]')&&t.toLowerCase().includes('parcela'))targets['given-a']=ranges(e,0,t.slice(0,t.indexOf('[given]')).trimEnd().length);
   if(t.includes('[given]')&&t.toLowerCase().includes('parcelb'))targets['given-b']=ranges(e,0,t.slice(0,t.indexOf('[given]')).trimEnd().length);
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
try{
 await fresh(noteA);await back();await shot('01-a-review');
 await approve();await kr();await shot('02-a-ready');
 await query(shortA,'FALSE');await shot('03-a-short-false');checks.push('A: the claim with the destination left out is FALSE');
 await query(someA,'TRUE');let proof=await page.locator('.proof-tree').innerText();assert.match(proof,/van carries parcela to riverside.*\[given\]/i);await shot('04-a-variable-true');checks.push('A: the claim with $place is TRUE from the stated destination');
 await page.locator('#kb-kr-editor').fill(both);await page.getByRole('button',{name:'Query',exact:true}).click();assert.match(await page.locator('body').innerText(),/Use reviewed encoding before querying/);checks.push('adding B\'s note requires a fresh review');
 await fresh(both,shortB);await back();assert.match(await page.locator('.back-translation').innerText(),/van carries parcelb/i);await shot('05-b-review');
 await approve();await kr();await query(shortB,'TRUE');await shot('06-b-short-true');checks.push('B: the claim that also leaves the destination out is TRUE');
 await query(someB,'FALSE');await shot('07-b-variable-false');checks.push('B: the claim with $place is FALSE; no note states B\'s destination');
 await reviewed(both+'\n'+broken,onA);await shot('08-broken-ready');
 await query(onA,'FALSE');await shot('09-broken-a-false');checks.push('broken rule misses A, whose note states Riverside');
 await query(onB,'TRUE');proof=await page.locator('.proof-tree').innerText();assert.match(proof,/by recorded source/);assert.match(proof,/van carries parcelb.*\[given\]/i);assert.ok(!proof.includes('FALSE'));await shot('10-broken-b-true');checks.push('broken rule reaches B, whose note leaves the destination empty');
 await reviewed(both+'\n'+repaired,onA);await shot('11-repaired-ready');
 await query(onA,'TRUE');proof=await page.locator('.proof-tree').innerText();assert.match(proof,/by recorded source/);assert.match(proof,/van carries parcela to riverside.*\[given\]/i);assert.ok(!proof.includes('FALSE'));await shot('12-repaired-a-true');checks.push('repaired rule reaches A in a fresh knowledge base without the broken rule');
 await query(onB,'TRUE');proof=await page.locator('.proof-tree').innerText();assert.match(proof,/van carries parcelb.*\[given\]/i);assert.ok(!proof.includes('FALSE'));await shot('13-repaired-b-true');checks.push('repaired rule also reaches B\'s empty destination');
 await query(someB,'FALSE');await shot('14-repaired-b-claim-false');checks.push('a claim variable still finds no stated destination for B');
 assert.deepEqual(pageErrors,[]);
 const receipt={date:'2026-11-20',surface:'Real bundled Dioxus playground served on loopback; public deployment not contacted.',manifest,playgroundWasmSha256,fontconfigSha256,blockedRemoteOrigins:[...blockedOrigins],viewport:[1280,720],scale:3,browser:await browser.version(),checks,pageErrors,captures,allPassed:true};
 await writeFile(out+'/receipt.json',JSON.stringify(receipt,null,2)+'\n');console.log('PASS',checks.length,'browser checks;',captures.length,'captures');
}catch(e){if(page){await page.screenshot({path:out+'/failure.png'});await writeFile(out+'/failure.txt',await page.locator('body').innerText());}throw e;}
finally{await browser.close();await new Promise(r=>server.close(r));}
````

</details>

<details>
<summary>build/author.py</summary>

````python
"""Rebuild generated artwork and the authored Lesson 5 package. Recipe is archived in notes.md."""
import base64, hashlib, html, json, re
from pathlib import Path

P=Path(__file__).resolve().parents[1]
OUT=P/'build/cards';OUT.mkdir(parents=True,exist_ok=True)
J=lambda v:json.dumps(v,ensure_ascii=False)
E=lambda s:html.escape(s,quote=True)
BG='#0b0b10';INK='#f4f3ef';MUTED='#908f9a';ACC='#f2542d';PANEL='#15151e';EDGE='#3a3a4a'
MONO='IBM Plex Mono'
scenes={};lines=[];sections={}
def text(id,x,y,s,size=32,color=INK,font='IBM Plex Sans',anchor='start'):
    return f'<text id="{id}" x="{x}" y="{y}" font-family="{font}" font-size="{size}" font-weight="700" fill="{color}" text-anchor="{anchor}">{E(s)}</text>'
def rect(id,x,y,w,h,color=PANEL,stroke=EDGE,r=16):
    return f'<rect id="{id}" x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{color}" stroke="{stroke}" stroke-width="2"/>'
def group(id,s):return f'<g id="{id}">{s}</g>'
def heading(kicker,title,sub=''):
    return text('kicker',60,58,'// '+kicker,21,ACC)+text('title',60,120,title,45,font='Space Grotesk')+(text('subtitle',60,166,sub,25,MUTED) if sub else '')
def art(name,body,targets,shape=(1280,720)):
    w,h=shape
    svg=f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">'+rect('background',0,0,w,h,BG,BG,0)+body+'</svg>\n'
    (OUT/(name+'.svg')).write_text(svg)
    scenes[name]={'url':'build/cards/'+name+'.svg','targets':{k:({'element':v,'continuity':name+'-'+k} if isinstance(v,str) else {'elements':v,'continuity':name+'-'+k}) for k,v in targets.items()}}
def span(scene,key,s):scenes[scene]['targets'][key]['span']={'text':s}
def block(id,x,y,title,body):
    return group(id,rect(id+'-box',x,y,540,225)+text(id+'-title',x+32,y+52,title,35,font='Space Grotesk')+text(id+'-body',x+32,y+119,body,29)+text(id+'-note',x+32,y+176,'A note in the van’s log',22,MUTED))
def code_row(id,y,parts,indent=0,x=92,size=29):
    s=f'<text id="{id}" x="{x+indent}" y="{y}" font-family="{MONO}" font-size="{size}" font-weight="700" fill="{INK}">'
    for token,content in parts:s+=f'<tspan id="{token}">{E(content)}</tspan>'
    return s+'</text>'
# SVG collapses leading spaces, so the wrapped lines are indented by position:
# four IBM Plex Mono advances at this size (4 x 0.6 x 29, rounded).
INDENT=70

# The van and its log.
body=heading('THE DRIVER’S LOG','Two parcels leave on the van.')
body+=block('a',60,200,'Parcel A','To Riverside')+block('b',680,200,'Parcel B','Destination not written yet')
body+=text('log',60,520,'Each note says which parcel the van carries,',33)+text('log-2',60,570,'and where to, when that is known.',33)
body+=text('limit',60,650,'The shop, its van and its log are a fictional teaching example.',24,MUTED)
art('van',body,{'both':['a-title','b-title'],'a':'a-title','b':'b-title','a-dest':'a-body','b-dest':'b-body','log':'log'})

body=heading('NEURO-SYMBOLIC LESSON 5','The Place You Leave Empty','Reasoning from First Principles')
for i,(id,title,desc) in enumerate([('not-stated','Not stated','What an empty place means'),('some-value','Some value','Written with a variable'),('in-rule','In a rule','Same idea, one difference')]):
    x=60+i*400;body+=rect(id+'-box',x,255,360,235)+text(id,x+26,315,title,38,font='Space Grotesk')+text(id+'-a',x+26,379,desc,23,MUTED)
body+=text('goal',60,590,'An empty place means “not stated”.',37)
body+=text('limit',60,664,'It is not a wildcard that matches any value.',25,MUTED)
art('purpose',body,{'not-stated':'not-stated','some-value':'some-value','in-rule':'in-rule','goal':'goal','limit':'limit'})

# The five places of carries, with Parcel A's note.
cols=[('carrier','Van'),('cargo','ParcelA'),('destination','Riverside'),('origin','not stated'),('route','not stated')]
body=heading('FIVE PLACES','One predicate, five places')
body+=rect('table',60,200,1160,210)
for i,(name,val) in enumerate(cols):
    x=60+i*232
    body+=text('h-'+name,x+28,262,name,27,MUTED,MONO)
    body+=text('v-'+name,x+28,350,val,30,INK,MONO) if val!='not stated' else text('v-'+name,x+28,350,val,27,MUTED)
body+=rect('code-panel',60,445,1160,95)+text('code',92,505,'carries(Van, ParcelA, Riverside).',31,font=MONO)
body+=text('footer',60,620,'Each place left out is recorded as “not stated”.',31)
art('places',body,{**{'h-'+n:'h-'+n for n,_ in cols},**{'v-'+n:'v-'+n for n,_ in cols},'code':'code','footer':'footer'})

# Two different claims about Parcel A.
body=heading('SAY WHAT YOU MEAN','Two different claims')
for x,id,title,code,meaning in [(60,'not-stated','Not stated','carries(Van, ParcelA).','destination: not stated'),(660,'some','Some destination','carries(Van, ParcelA, $place).','destination: some stated value')]:
    body+=rect(id+'-box',x,215,560,300)+text(id,x+28,280,title,36,font='Space Grotesk')+text(id+'-code',x+28,375,code,26,font=MONO)+text(id+'-meaning',x+28,455,meaning,25,MUTED)
body+=text('footer',60,610,'Lesson 4’s variable says “some value”.',31)
art('meaning',body,{'not-stated':'not-stated','not-stated-code':'not-stated-code','some':'some','some-code':'some-code','some-var':'some-code','footer':'footer'})
span('meaning','some-var','$place')

# Parcel A and Parcel B side by side.
body=heading('SIDE BY SIDE','Two notes, two results')
body+=rect('table',60,200,1160,330)
body+=text('col-a',600,262,'Parcel A',33,font='Space Grotesk')+text('col-a-note',600,300,'states Riverside',24,MUTED)
body+=text('col-b',920,262,'Parcel B',33,font='Space Grotesk')+text('col-b-note',920,300,'leaves it empty',24,MUTED)
for y,row,label,a,b in [(395,'left','Destination left out','FALSE','TRUE'),(475,'var','With $place','TRUE','FALSE')]:
    body+=text('row-'+row,92,y,label,29)+text('a-'+row,600,y,a,30,font=MONO)+text('b-'+row,920,y,b,30,font=MONO)
body+=text('footer',60,610,'A claim variable needs a destination that a note states.',30)
art('compare',body,{'col-a-note':'col-a-note','col-b-note':'col-b-note','results':['a-left','b-left','a-var','b-var'],'footer':'footer'})

# Writing "not stated" with the underscore.
body=heading('WRITING “NOT STATED”','The underscore says it explicitly')
body+=rect('panel',60,215,1160,250)
body+=text('left-out',92,290,'carries(Van, ParcelB).',31,font=MONO)+text('left-out-note',700,290,'destination left out',25,MUTED)
body+=text('underscore',92,395,'carries(Van, ParcelB, _).',31,font=MONO)+text('underscore-note',700,395,'destination written as _',25,MUTED)
body+=text('footer',60,560,'Both say the same thing: the destination is not stated.',31)
art('underscore',body,{'left-out':'left-out','underscore':'underscore','underscore-mark':'underscore','footer':'footer'})
span('underscore','underscore-mark','_')

def rule_card(name,title,rows,readings):
    body=heading('A RULE FOR THE VAN LIST',title)+rect('code-panel',60,215,1160,280)
    ids=[]
    for id,y,indent,parts in rows:body+=code_row(id,y,parts,indent);ids+=[id]+[x for x,_ in parts]
    for i,(id,s) in enumerate(readings):body+=text(id,60,580+i*58,s,28,MUTED if i==0 and len(readings)==1 else INK);ids.append(id)
    art(name,body,{k:k for k in ids})
    for key,value in scenes[name]['targets'].items():
        if key in ('all','arrow','list'):value['span']={'text':{'all':'all','arrow':'->','list':'OnTheVan'}[key]}
rule_card('rule-broken','Every parcel the van carries is on the list',[
 ('binder',285,0,[('all','all '),('var-p','$p'),('colon',':')]),
 ('condition',365,INDENT,[('c-prefix','carries(Van, '),('c-var','$p'),('c-close',')')]),
 ('conclusion',445,INDENT,[('arrow','-> '),('m-prefix','member('),('m-var','$p'),('list',', OnTheVan)'),('period','.')])],
 [('gap','The condition leaves the destination out: “not stated”.')])
rule_card('rule-repaired','Every parcel, wherever it goes',[
 ('binder',285,0,[('all','all '),('var-p','$p'),('comma',', '),('var-place','$place'),('colon',':')]),
 ('condition',365,INDENT,[('c-prefix','carries(Van, '),('c-var','$p'),('c-comma',', '),('c-place','$place'),('c-close',')')]),
 ('conclusion',445,INDENT,[('arrow','-> '),('m-prefix','member('),('m-var','$p'),('list',', OnTheVan)'),('period','.')])],
 [('rule-reading','In a rule, a variable matches a stated value or an empty place.'),('claim-reading','In a claim, a variable needs a stated value.')])

body=heading('NO ARGUMENTS AT ALL','A note that names no one')
body+=rect('panel',60,205,1160,340)
body+=text('note-label',92,268,'Note',24,MUTED)+text('note',260,268,'carries().',31,font=MONO)
for i,(id,claim,verdict) in enumerate([('c1','carries().','TRUE'),('c2','carries(Van).','FALSE'),('c3','carries($who).','FALSE')]):
    y=360+i*70;body+=text(id+'-label',92,y,'Claim',24,MUTED)+text(id,260,y,claim,31,font=MONO)+text(id+'-v',900,y,verdict,31,font=MONO)
body+=text('footer',60,625,'Every place in the note is “not stated”.',30)
art('no-args',body,{'note':'note','c1':'c1','c1-v':'c1-v','c2':'c2','c2-v':'c2-v','c3':'c3','c3-v':'c3-v','footer':'footer'})

body=heading('ANOTHER NOTE, THE SAME IDEA','Noor receives Parcel C from Mira.')
for i,(name,val) in enumerate([('recipient','Noor'),('gift','ParcelC'),('donor','Mira')]):
    x=92+i*300;body+=text('h-'+name,x,225,name,26,MUTED,MONO)+text('v-'+name,x,272,val,30,INK,MONO)
body+=rect('panel',60,305,1160,265)
body+=text('note-label',92,368,'Note',24,MUTED)+text('note',260,368,'receives(Noor, ParcelC, Mira).',30,font=MONO)
for i,(id,claim,verdict) in enumerate([('c1','receives(Noor, ParcelC).','FALSE'),('c2','receives(Noor, ParcelC, $sender).','TRUE')]):
    y=448+i*70;body+=text(id+'-label',92,y,'Claim',24,MUTED)+text(id,260,y,claim,30,font=MONO)+text(id+'-v',960,y,verdict,30,font=MONO)
body+=text('footer',60,640,'The note states the donor, so leaving it out is a different claim.',27,MUTED)
art('receives',body,{'title':'title','h-recipient':'h-recipient','h-gift':'h-gift','h-donor':'h-donor','note':'note','c1':'c1','c1-v':'c1-v','c2':'c2','c2-v':'c2-v','sender':'c2'})
span('receives','sender','$sender')

body=heading('NEURO-SYMBOLIC LESSON 5','What an empty place means')
for i,(id,s) in enumerate([('one','An empty place means “not stated”.'),('two','A claim variable needs a stated value.'),('three','A rule variable also matches an empty place.')]):body+=text(id,60,270+i*85,s,34)
body+=text('next',60,608,'Next: and, or and not.',31,ACC)
art('closing',body,{k:k for k in ['one','two','three','next']})

for name,title,label,detail in [('short-van','One van. One note.','Parcel A','Destination: Riverside.'),('short-close','An empty place means not stated.','Blank is not any.','Write what you mean.')]:
    b=text('kicker',44,48,'// SYMBOLIC REASONING',20,ACC)
    words=title.split();width=25;parts=[];current=''
    for w in words:
        if len(current+' '+w)>width:parts.append(current);current=w
        else:current=(current+' '+w).strip()
    if current:parts.append(current)
    for i,s in enumerate(parts):b+=text('title-'+str(i),44,115+i*53,s,45,font='Space Grotesk')
    b+=rect('panel',44,235,632,270)+text('label',78,315,label,39)
    wrapped=[];current=''
    for w in detail.split():
        if len(current+' '+w)>29:wrapped.append(current);current=w
        else:current=(current+' '+w).strip()
    if current:wrapped.append(current)
    for i,s in enumerate(wrapped):b+=text('detail-'+str(i),78,391+i*47,s,30,MUTED)
    b+=text('footer',44,578,'Neuro-Symbolic Lesson 5',27)
    art(name,b,{'label':'label','detail':'detail-0'},(720,620))
span('short-van','detail','Riverside')

def sec(id,title):sections[id]=title
def add(section,text_,scene,cues=(),camera=None,cut='long'):
    n=1+sum(l['section']==section for l in lines)
    d={'id':f'v03b-{section}-{n:02d}','section':section,'show':text_,'scene':scene,'source':'notes.md#v03b-'+section,'only':[cut]}
    if cues:d['emphasis']=[{'id':'focus-'+str(i+1),'target':target,'phrase':phrase} for i,(target,phrase) in enumerate(cues)]
    if camera:d['camera']=camera;d['camera_vertical']=camera
    lines.append(d)

# NARRATION_START
sec('van','The van and its log')
add('van',"Both parcels from our small shop met the dispatch checklist, and today they leave on the shop's van.",'van',[('both','Both parcels')])
add('van','The driver keeps a log. Each note says which parcel the van carries, and where to, when that is known.','van',[('log','Each note')])
add('van',"Parcel A's note says the van carries it to Riverside.",'van',[('a-dest','to Riverside')])
add('van',"Nobody had written Parcel B's destination yet, so its note says only that the van carries it.",'van',[('b-dest','Nobody had written')])
add('van',"Welcome to Neuro-Symbolic Lesson 5. We're learning to make reasoning explicit, one step at a time.",'purpose')
add('van','Today we look at one small idea: what a place means when we leave it empty.','purpose',[('not-stated','leave it empty')])
add('van','An empty place means not stated. Once that is clear, our claims and rules say exactly what we mean.','purpose',[('goal','An empty place means not stated')])

sec('places','Five places in one note')
add('places','In Lesson 3, we saw that every predicate has a fixed number of places.','places')
add('places','The predicate carries has five: the carrier, the cargo, the destination, the origin, and the route.','places',[('h-carrier','the carrier'),('h-cargo','the cargo'),('h-destination','the destination'),('h-origin','the origin'),('h-route','the route')])
add('places',"Parcel A's note fills three of them: the van, the parcel, and Riverside.",'places',[('v-carrier','the van'),('v-cargo','the parcel'),('v-destination','and Riverside')])
add('places','In Nibli KR, that note reads: carries, Van, Parcel A, Riverside.','places',[('code','that note reads')])
add('places',"The origin and the route are not written. The note simply doesn't state them.",'places',[('v-origin','The origin'),('v-route','and the route')])
add('places','Each place we leave out is recorded as not stated. That phrase, not stated, is the key to this lesson.','places',[('footer','recorded as not stated')])

sec('left-out','Leave the destination out of a claim')
add('left-out',"Here is the playground. Parcel A's note is in the knowledge base, and its reading keeps the destination: Van carries Parcel A to Riverside.",'pg-01-a-review',[('review-a','Van carries Parcel A to Riverside')],'review')
add('left-out','We select Use reviewed encoding, so the note is ready for evaluation.','pg-01-a-review',[('review-action','Use reviewed encoding')],'review')
add('left-out',"Suppose someone only wants to know whether the van carries Parcel A. The destination doesn't matter to them, so they leave it off.",'pg-02-a-ready',camera='inputs')
add('left-out','In the separate claim field, they write carries, Van, Parcel A, and nothing more.','pg-02-a-ready',[('claim-a-short','they write')],'claim')
add('left-out','The result is FALSE.','pg-03-a-short-false',[('false','FALSE')],'result')
add('left-out',"That can feel wrong at first. Parcel A's note does say that the van carries it.",'pg-03-a-short-false',camera='result')
add('left-out','But in a claim, an empty destination means what it means anywhere else: not stated.','pg-03-a-short-false',camera='proof')
add('left-out',"The explanation points at the gap. Nothing establishes a destination of underscore, the playground's mark for not stated.",'pg-03-a-short-false',[('why-gap','a destination of underscore')],'proof')
add('left-out',"Parcel A's note states Riverside. So the claim says the van carries Parcel A, destination not stated, and no note says that.",'pg-03-a-short-false',[('kb-riverside','states Riverside')],'inputs')
add('left-out','An empty place matches only another empty place. It is not a wildcard that accepts any value.','pg-03-a-short-false',camera='proof')
add('left-out',"FALSE here means not derivable from our records. It doesn't mean the van left Parcel A behind.",'pg-03-a-short-false',[('false','not derivable')],'result')

sec('some','Say some destination with a variable')
add('some','If we mean to some destination, we have to write that.','meaning',[('some','to some destination')])
add('some','Here we write dollar place: a variable, as in Lesson 4, a dollar sign with a name we choose.','meaning',[('some-var','dollar place')])
add('some','In the claim, dollar place takes the destination position.','pg-04-a-variable-true',[('claim-var','dollar place')],'claim')
add('some','Now the claim says the van carries Parcel A to some destination.','pg-04-a-variable-true',camera='claim')
add('some','The result is TRUE.','pg-04-a-variable-true',[('proof-true','TRUE')],'proof')
add('some','The explanation shows the destination that the note states: to Riverside. The origin and the route print as underscores, because they are not stated.','pg-04-a-variable-true',[('proof-dest','to Riverside'),('proof-gaps','print as underscores')],'proof')
add('some',"The variable found a value because Parcel A's note wrote one down.",'pg-04-a-variable-true',camera='proof')

sec('unstated','A note with no destination')
add('unstated','Parcel B was packed before anyone knew where it was going, so nobody wrote its destination down.','van',[('b-dest','before anyone knew')])
add('unstated','So its note says only that the van carries Parcel B.','pg-05-b-review',[('review-b','the van carries Parcel B')],'review')
add('unstated','We add that note and review it again before evaluating anything. Its reading has no destination at all.','pg-05-b-review',[('review-action','review it again')],'review')
add('unstated','The claim with the destination left out is TRUE for Parcel B.','pg-06-b-short-true',[('proof-true','TRUE')],'proof')
add('unstated','The explanation shows it as to underscore: both the note and the claim leave the destination empty, so they match.','pg-06-b-short-true',[('proof-to-gap','to underscore')],'proof')
add('unstated','We could also write that underscore ourselves, as the last argument.','underscore',[('underscore-mark','that underscore')])
add('unstated','Writing it says exactly what leaving the place out says: the destination is not stated. Both forms make the same claim.','underscore',[('footer','the destination is not stated')])
add('unstated','Now the claim with dollar place: the van carries Parcel B to some destination.','pg-07-b-variable-false',[('claim-var','dollar place')],'claim')
add('unstated','This time, the result is FALSE.','pg-07-b-variable-false',[('proof-false','FALSE')],'proof')
add('unstated','The variable needs a destination that a note actually states.','pg-07-b-variable-false',camera='proof')
add('unstated','The engine tries the destinations it knows. Riverside is the only one on record, and no note sends Parcel B there.','pg-07-b-variable-false',[('why-riverside','Riverside is the only one')],'proof')
add('unstated','A variable in a claim cannot recover a value that nobody wrote down.','pg-07-b-variable-false',camera='proof')
add('unstated','So the same two claims give opposite results for our two parcels.','compare',[('results','opposite results')])
add('unstated',"Parcel B's note leaves the destination empty, and Parcel A's note states one. That difference decides both results.",'compare',[('col-b-note','leaves the destination empty'),('col-a-note',"Parcel A's note states one")])

sec('rule','A rule that leaves a place out')
add('rule','Places matter inside rules too. The shop keeps a list of the parcels on the van, called On The Van.','rule-broken',[('list','On The Van')])
add('rule','Someone writes a rule for it: for every parcel, if the van carries that parcel, then the parcel is on that list.','rule-broken',[('binder','for every parcel'),('condition','if the van carries that parcel'),('conclusion','then the parcel is on that list')])
add('rule','The rule looks right. But its condition leaves the destination out.','rule-broken',[('gap','leaves the destination out')])
add('rule','An empty place in a rule means not stated, just as it does in a claim. So this rule speaks only about notes whose destination was not stated.','rule-broken',[('condition','speaks only about notes')])
add('rule','In the playground, the rule sits beside both notes in the knowledge base, and the encoding has been reviewed.','pg-08-broken-ready',[('kb-broken','the rule sits beside')],'kb')
add('rule','We evaluate the claim that Parcel A is on the van list. The van does carry Parcel A, so the shop expects it to be there.','pg-08-broken-ready',[('claim-on-a','Parcel A is on the van list')],'claim')
add('rule',"The result is FALSE. Parcel A's note states Riverside, so the rule passes it by.",'pg-09-broken-a-false',[('false','FALSE')],'result')
add('rule','For Parcel B, the result is TRUE.','pg-10-broken-b-true',[('proof-true','TRUE')],'proof')
add('rule',"The proof cites the rule and Parcel B's note, whose destination prints as underscore, exactly as the rule's condition leaves it.",'pg-10-broken-b-true',[('citation','cites the rule'),('given-b',"Parcel B's note")],'proof')

sec('repair','Repair the rule with a variable')
add('repair','The writer meant every parcel the van carries, wherever it goes. So we say that, with a variable for the destination.','rule-repaired',[('c-place','a variable for the destination')])
add('repair','The repaired rule reads: for every parcel and every destination, if the van carries that parcel there, then the parcel is on the list.','rule-repaired',[('binder','for every parcel and every destination'),('condition','if the van carries that parcel there'),('conclusion','then the parcel is on the list')])
add('repair','The only change is the variable in the destination position; the condition and the conclusion stay the same.','rule-repaired',[('c-place','the variable in the destination position')])
add('repair','We try it in a fresh knowledge base, without the first rule, so nothing hides the result.','pg-11-repaired-ready',[('kb-repaired','a fresh knowledge base')],'kb')
add('repair',"Parcel A is now on the list. The proof cites the repaired rule and A's note, with its destination, Riverside.",'pg-12-repaired-a-true',[('citation','cites the repaired rule'),('given-a',"A's note")],'proof')
add('repair','Parcel B is on the list as well.','pg-13-repaired-b-true',[('proof-true','on the list as well')],'proof')
add('repair',"Its note left the destination empty, and the rule's variable still matched it.",'pg-13-repaired-b-true',[('given-b','left the destination empty')],'proof')
add('repair','That is the difference to keep: a variable in a rule matches a stated value or an empty place. A variable in a claim needs a stated value.','rule-repaired',[('rule-reading','a variable in a rule'),('claim-reading','A variable in a claim')])
add('repair',"In this same knowledge base, the claim that the van carries Parcel B to dollar place is still FALSE. The rule's variable reached Parcel B; the claim's variable does not.",'pg-14-repaired-b-claim-false',[('false','still FALSE')],'result')
add('repair',"One more detail: the repaired rule still leaves the origin and the route out. Those places still mean not stated, and our notes don't state them either.",'places',[('v-origin','the origin'),('v-route','and the route')])

sec('empty-note','A note with no arguments')
add('empty-note','A note can even leave every place empty. Written with empty parentheses, carries says that something carried something, and names no one.','no-args',[('note','empty parentheses')])
add('empty-note','It supports exactly one claim: carries with empty parentheses. A claim that names a carrier is FALSE, and so is a claim with a variable, because no place in the note is stated.','no-args',[('c1','exactly one claim'),('c2-v','names a carrier'),('c3-v','a claim with a variable')])

sec('variation','The same idea in another note')
add('variation','The same idea works with any predicate. A delivery note says that Noor receives Parcel C from Mira.','receives',[('title','Noor receives Parcel C from Mira')])
add('variation','The places of receives are the recipient, the gift, and the donor.','receives',[('h-recipient','the recipient'),('h-gift','the gift'),('h-donor','and the donor')])
add('variation','The claim that Noor receives Parcel C, with the donor left out, is FALSE. The note states Mira.','receives',[('c1','the donor left out'),('c1-v','is FALSE')])
add('variation','With dollar sender in that place, the claim is TRUE, because the note states a donor.','receives',[('sender','dollar sender'),('c2-v','the claim is TRUE')])

sec('closing','What an empty place means')
add('closing','Here is what we found.','closing')
add('closing','An empty place means not stated, and it matches only another empty place.','closing',[('one','An empty place means not stated')])
add('closing','To mean some value, write a variable. In a claim, a variable needs a stated value.','closing',[('two','In a claim')])
add('closing','In a rule, a variable matches a stated value or an empty place. A rule that leaves a place out speaks only about notes that left it out too.','closing',[('three','In a rule')])
add('closing','Saying exactly what we mean is part of the symbolic foundation of this course: the engine checks exactly what we write.','closing')
add('closing',"Next, we'll join claims with and, or, and not.",'closing',[('next','and, or, and not')])

sec('short-story','')
add('short-story',"A shop's van carries Parcel A to Riverside, and the driver's log says exactly that.",'short-van',[('detail','to Riverside')],cut='short')
add('short-story','Someone leaves the destination off a claim, because they only want to know whether the van carries Parcel A.','pg-02-a-ready',[('claim-a-short','leaves the destination off')],'claim',cut='short')
add('short-story','The result is FALSE.','pg-03-a-short-false',[('proof-false','FALSE')],'proof',cut='short')
add('short-story',"In this engine, an empty place means not stated. It doesn't mean any destination.",'pg-03-a-short-false',[('why-gap','an empty place means not stated')],'proof',cut='short')
add('short-story','The note says Riverside, so a claim with its destination not stated matches no note.','short-van',[('detail','The note says Riverside')],cut='short')
add('short-story','Write a variable, dollar place, in that position when you mean to some destination.','pg-04-a-variable-true',[('claim-var','dollar place')],'claim',cut='short')
add('short-story','Now the claim is TRUE, because the note states a destination: Riverside.','pg-04-a-variable-true',[('true','TRUE')],'short-proof',cut='short')
add('short-story','Blank is not any. Leave a place empty only when you mean not stated, and write a variable when you mean some value.','short-close',[('label','Blank is not any')],cut='short')
# NARRATION_END

# Import measured screenshot geometry; preserve the whole real playground image.
broken='all $p: carries(Van, $p) -> member($p, OnTheVan).';repaired='all $p, $place: carries(Van, $p, $place) -> member($p, OnTheVan).'
raw_names={'review-a':'review-text/Van carries ParcelA to Riverside/1','review-b':'review-text/Van carries ParcelB/1','review-action':'review-action',
 'claim-a-short':'claim-text/carries(Van, ParcelA)./1','claim-var':'claim-text/$place/1','claim-on-a':'claim-text/member(ParcelA, OnTheVan)./1',
 'false':'result-verdict','true':'result-verdict','proof-true':'proof-verdict/TRUE/1','proof-false':'proof-verdict/FALSE/1','why-gap':'why/carries.destination(_)/1','why-riverside':'why/carries.destination(riverside)/1',
 'kb-riverside':'kb-text/Riverside/1','kb-broken':'kb-text/'+broken+'/1','kb-repaired':'kb-text/'+repaired+'/1',
 'proof-dest':'proof-verdict/to Riverside/1','proof-gaps':'proof-verdict/from _ via _/1','proof-to-gap':'proof-verdict/to _/1',
 'citation':'derived-row','given-a':'given-a','given-b':'given-b'}
views={'kb':['kb'],'claim':['claim-field'],'result':['claim-field','result'],'proof':['proof-content'],'review':['review','review-action'],'inputs':['kb','claim-field'],'short-proof':['proof-all-ink','result']}
for name in sorted({l['scene'] for l in lines if l['scene'].startswith('pg-')}):
    state=name[3:];path=P/f'build/playground/{state}.targets.json';receipt=json.loads(path.read_text());available=receipt['targets']
    image=(P/receipt['image']).read_bytes()
    assert hashlib.sha256(image).hexdigest()==receipt['sha256']
    encoded=base64.b64encode(image).decode()
    (OUT/(name+'.svg')).write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="720" viewBox="0 0 1280 720"><image id="screen" x="0" y="0" width="1280" height="720" preserveAspectRatio="none" href="data:image/png;base64,{encoded}"/></svg>\n')
    t={};cams={}
    wanted={c['target'] for l in lines if l['scene']==name for c in l.get('emphasis',[])}
    for key in sorted(wanted):
        raw=raw_names[key];assert raw in available,(state,key,raw)
        t[key]={'element':'screen','capture':{'receipt':str(path.relative_to(P)),'target':raw},'continuity':state+'-'+key}
    for cam in sorted({l.get('camera','wide') for l in lines if l['scene']==name}):
        if cam=='wide':cams[cam]={'viewport':True};continue
        names=[]
        for raw in views[cam]:
            assert raw in available,(state,cam,raw)
            key='region-'+raw;names.append(key)
            t[key]={'element':'screen','capture':{'receipt':str(path.relative_to(P)),'target':raw}}
        cams[cam]={'union':names}
    scenes[name]={'url':'build/cards/'+name+'.svg','targets':t,'cameras':cams}
# Cards used only by the cut that needs them keep every target; drop scenes no line uses.
used={l['scene'] for l in lines}
for name in [n for n in scenes if n not in used]:del scenes[name]

header='''schema = 1
[meta]
title = "The Place You Leave Empty"
subtitle = "Reasoning from First Principles"
language = "en"
strict = true
default_scene = "van"

[voice]
draft = "piper:en_US-joe-medium"
length_scale = 1.04
respell = [{ text = "Nibli KR", say = "Nibbly K R" }, { text = "Nibli", say = "Nibbly" }, { text = "Parcel A", say = "Parcel, A" }, { text = "Parcel B", say = "Parcel, B" }, { text = "Parcel C", say = "Parcel, C" }]
heard_as = [{ heard = "nibbly", means = "nibli" }, { heard = "nibley", means = "nibli" }]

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
banned = ['\\bask(?:s|ed|ing)?\\b', '\\bquestions?\\b', '\\bpause and\\b', '\\bpredict\\b', 'UNDETERMINED']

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
description = "Neuro-Symbolic Lesson 5 stays with the parcel shop. An argument place left empty means not stated, a variable says some value, and a variable in a rule also matches an empty place. The shop and its records are fictional."
tags = ["neuro-symbolic reasoning", "Nibli KR", "symbolic reasoning", "knowledge representation"]

[publish.titles]
youtube = "The Place You Leave Empty | Neuro-Symbolic Lesson 5"
youtube-shorts = "Blank Is Not Any | Neuro-Symbolic Lesson 5"
'''
def toml_value(v):
    if isinstance(v,dict):return '{ '+', '.join(k+' = '+toml_value(x) for k,x in v.items())+' }'
    if isinstance(v,list):return '['+', '.join(toml_value(x) for x in v)+']'
    return J(v)
s=header
for key,title in sections.items():s+=f'\n[sections.{key}]\nlabel = ""\nchapter = {J(title)}\n'
for line in lines:
    s+='\n[[lines]]\n'+''.join(k+' = '+toml_value(v)+'\n' for k,v in line.items())
for name,scene in scenes.items():
    s+=f'\n[scenes.{name}]\nkind = "image"\nurl = {J(scene["url"])}\nscale = 3\n'
    for key,target in scene['targets'].items():s+=f'\n[scenes.{name}.targets.{key}]\n'+''.join(k+' = '+toml_value(v)+'\n' for k,v in target.items())
    for key,cam in scene.get('cameras',{}).items():s+=f'\n[scenes.{name}.cameras.{key}]\n'+''.join(k+' = '+toml_value(v)+'\n' for k,v in cam.items())
(P/'vidni.toml').write_text(s)
counts={cut:sum(len(re.findall(r"\b[\w]+(?:['’-][\w]+)*\b",l['show'])) for l in lines if cut in l['only']) for cut in ['long','short']}
(P/'build/writing.json').write_text(json.dumps({'words':counts,'lines':len(lines),'cuts':{cut:{'lines':sum(cut in l['only'] for l in lines),'cues':sum(len(l.get('emphasis',[])) for l in lines if cut in l['only'])} for cut in counts},'storyboard':lines},indent=2)+'\n')
REV='1a838250d2188c7bcc7f8e85ae4fcdd2ffd34f0d'
GH='https://github.com/dhilipsiva/nibli/blob/'+REV
notes='''# The Place You Leave Empty

**Neuro-Symbolic Lesson 5 · stable curriculum ID V03b · 2026-11-20**

This package follows the published Lesson 4. Its one objective: an argument place
left empty means "not stated", not "anything". The owner chose to stay with the
parcel shop of Lessons 2–4, using `carries`, and to write "some value" with a
variable only; the witness mark `?` stays with V11. The shop, its van and its log
are original fictional examples, not observations of real parcels.

## Production status

Script, source mapping and generated QUINE artwork are prepared. The main has
{long} scripted words and the Short {short}. Aim for about 8 minutes (hard ceiling
13 minutes, no minimum) and 45–60 seconds respectively; actual measured runtimes
belong in the synthetic-review receipt below after rendering.

Use the existing Piper en_US-joe-medium voice at length_scale 1.04. Every Vidni
command uses VIDNI_ASSISTANT=1. Native measured emphasis has a 3.0-second minimum;
several highlights may overlap. Natural speech continues while a highlight holds.
No audience questions, prediction tasks or response gaps belong in either cut.
All drafts use QUINE and Neuro-Symbolic Lesson 5 branding.

The existing page.html and .gitignore were created by `vidni new` and are unused
but preserved. Generated graphics, source DOM measurement receipts, scripts and
diagnostic media live in build/. No ownership, ratification or cue-verification
lock is written by hand. Synthetic review videos are diagnostic previews; they
are not owner-approved exports or a substitute for review of recorded narration.

## Narration and storyboard

Read these paragraphs as connected prose before recording individual stable
lines. The source for the fictional situation is this authored scenario; the
technical claims are grounded in R01–R05 below and the fixture and browser
receipts. Illustrations explain the model; playground pictures and verdicts are
real.

'''.format(**counts)
for section,title in sections.items():
    notes+=f'<a id="v03b-{section}"></a>\n### {title or "Standalone Short: Blank Is Not Any"}\n\n'
    for l in [x for x in lines if x['section']==section]:notes+=l['show']+'\n\n'
    notes+='| Line | Picture / framing | Spoken emphasis → measured target |\n|---|---|---|\n'
    for l in [x for x in lines if x['section']==section]:
        cue='; '.join('“'+c['phrase']+'” → `'+c['target']+'`' for c in l.get('emphasis',[])) or 'Keep context readable.'
        notes+=f'| `{l["id"]}` | `{l["scene"]}` · {l.get("camera","full illustration")} | {cue} |\n'
    notes+='\n'
notes+='''## Source receipts and representation limits

Public technical source revision: `'''+REV+'''`.
No retired Lojban syntax or proposed schema declarations are taught.

| Receipt | Public source | Supports |
|---|---|---|
| R01 | [Language contract]('''+GH+'''/NIBLI_KR.md), §3 term table, §5 and §14.3 | `_` or an omitted place is the value `Unspecified`; "an omitted place is an explicit `Unspecified` value, not a wildcard"; `pred()` leaves every place unspecified. |
| R02 | [Grammar]('''+GH+'''/nibli-kr/src/nibli_kr.pest) and [compiler padding]('''+GH+'''/nibli-semantics/src/semantic/compile.rs) | Omitted places are padded with `Unspecified` up to the predicate's arity; `_` is the explicit spelling; named arguments such as `destination:` fill the same place. |
| R03 | [Committed predicates]('''+GH+'''/nibli-lexicon/src/corpus/predicates.rs) | `carries(carrier, cargo, destination, origin, route)` with the curated template "{x1} carries {x2} to {x3} from {x4} via {x5}"; `receives(recipient, gift, donor)`; `member(member, set)`. |
| R04 | [Reasoner unification]('''+GH+'''/nibli-reason/src/kb.rs) and [witness domain]('''+GH+'''/nibli-reason/src/domain.rs) | An unspecified place matches only an unspecified place; a claim variable never takes the unspecified value; a rule's pattern variable binds whatever the matching note holds, including an unspecified place. |
| R05 | [Verdict contract]('''+GH+'''/README.md) and [playground guide]('''+GH+'''/mdbook/src/user/playground.md) | FALSE is not derivable, not proof of the negation; separate premises and claim; review before evaluation. |

The rule-variable behaviour is pinned by no engine test; it is shown here by the
course fixtures, with the broken and repaired rules in separate sessions. The
knowledge bases contain no `=` (O-14), the rule reads only asserted `carries`
facts (O-12), and nothing else reads `member` (O-16).

The local playground bundle prints names in lowercase ("parcela") and every
empty place as `_`, including in the proof row ("van carries parcelb to _ from _
via _"). The narration uses that underscore as the playground's mark for "not
stated". Two explanations need care, and no browser wording is hand-replaced:

- For B's claim with `$place`, the explanation reads "Nothing known establishes
  that carries.destination(riverside)." The engine tried Riverside, the only
  stated destination (O-08). The narration explains this instead of hiding it.
- For A's claim under the broken rule, the explanation names an internal term,
  `#3(parcela)`. That shot frames the claim and verdict only.

`carries()` is explained in both host and browser as a raw "structural proof", so
the no-argument note appears on a card backed by the fixture, not as a capture.
The `receives` variation is also a card. `OnTheVan` is a list name the lesson
chooses; it supplies no loading or dispatch semantics.

## Current coverage mapping

| Curriculum obligation | Main passage / evidence |
|---|---|
| CH02.03 a · omitted arguments · T | places and left-out: A's note fills three of five places; the claim with the destination left out is FALSE. |
| CH02.03 b · a rule without a place misses facts that fill it; the repair binds the place to a variable · T | rule and repair: the broken rule misses A; `$place` reaches A and B. |
| CH05.08 a · observative · T | empty-note: `carries()` names no participant. |
| CH05.08 b · explicit predicates · T | places: each filled place is an explicit participant. |
| CH05.08 c · a record with no arguments supports no claim that fills a place · T | empty-note: `carries()` supports only `carries()`; `carries(Van)` and `carries($who)` are FALSE. |
| CH09.10 a · missing places · T | left-out and unstated: the actual missing-place behaviour, not a wildcard. |
| CH09.10 b · broken rule and repair in separate sessions · D | repair: "a fresh knowledge base, without the first rule"; separate fixture sessions. |
| APP-A.01 y · omitted places and the literal unspecified term · T | unstated: writing `_` says the same as leaving the place out (fixture `parcel-underscore`). |
| APP-A.01 53 · the empty value prints differently by view · R | left-out and some: the playground prints `_`; the reference card carries the other spellings. |

Coverage family IDs, owners and tiers are retained. The Short reinforces "blank
is not any" with its own one-parcel setup; it is not a substitute for any
main-lesson obligation. Document and media checks do not establish beginner
comprehension. Owner review and feedback from a learner remain pending.

## Companion reference

The van's log:

```text
carries(Van, ParcelA, Riverside).
carries(Van, ParcelB).
```

In the separate claim field, `carries(Van, ParcelA).` is FALSE and
`carries(Van, ParcelA, $place).` is TRUE. For Parcel B, `carries(Van, ParcelB).`
is TRUE and `carries(Van, ParcelB, $place).` is FALSE. `carries(Van, ParcelB, _).`
says the same as leaving the destination out.

The rule that leaves the destination out, and its repair, each in its own fresh
knowledge base with both notes:

```text
all $p: carries(Van, $p) -> member($p, OnTheVan).
all $p, $place: carries(Van, $p, $place) -> member($p, OnTheVan).
```

With the first rule, `member(ParcelA, OnTheVan).` is FALSE and
`member(ParcelB, OnTheVan).` is TRUE. With the second, both are TRUE, while
`carries(Van, ParcelB, $place).` stays FALSE. The repaired rule still leaves the
origin and route out, so it would miss a note that states an origin. The host
interface puts `? ` before a claim; that prefix is not part of the browser input.

## Evidence and reproducibility

[Parcel fixture notes](../../../nibli/book/editorial/youtube-course/fixtures/V03b/parcel-notes.md)
link the sessions, expectations and both-profile captures. Expectations were
saved before the fixture run; two text expectations corrected after it are
disclosed with both hashes. The historical engineering fixtures for V03b are
preserved unchanged.

`build/playground/receipt.json` records real browser checks, build hashes, source
text and measured screenshot targets. Each measurement binds exact PNG bytes;
no highlight rectangle is estimated from an image. Authored SVG targets bind
exact text elements. The native renderer applies camera transforms and checks
highlight clipping and caption collisions on every active frame.

Rebuild with the pinned Vidni Nix environment, after restoring the scripts in
the recipe archive:

```sh
python3 build/run_fixtures.py
node build/capture_playground.mjs
python3 build/author.py
VIDNI_ASSISTANT=1 vidni validate .
VIDNI_ASSISTANT=1 vidni cues propose . --voice draft
VIDNI_ASSISTANT=1 vidni cues preview . --voice draft
```

Run the generation scripts only before owner revisions, or reconcile those
revisions into the recipe first. Never overwrite later edits or recordings by
blindly replaying a writing-stage generator. The renderer owns generated locks.

<a id="synthetic-review"></a>
## Synthetic review delivery

Pending the render and synchronized inspection. No owner approval is implied by
technical checks. Cue proposals are advisory. Unmarked exports follow an
explicit owner confirmation of the exact reviewed cuts, as required by
[Vidni's assistant protocol](../../docs/assistant.md).

When the owner later records the final narration, deliver the full publishing
copy package automatically: YouTube title and description with measured
chapters, separate Short copy, LinkedIn, Facebook, X.com, Threads and Instagram
link posts, and WhatsApp Status and Instagram Reels captions. Use
`[YouTube link]` until a URL is supplied. This synthetic pass does not record,
ratify, release, upload or post anything.
'''
(P/'notes.md').write_text(notes)
print('Authored',len(lines),'lines;',counts,'words;',len(scenes),'scenes')
````

</details>

<details>
<summary>build/check_art.mjs</summary>

````javascript
import {chromium} from '/home/dhilipsiva/projects/dhilipsiva/nibli-learn/node_modules/playwright/index.mjs';
import {readdir,readFile,writeFile} from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
const dir=fileURLToPath(new URL('./cards/',import.meta.url));
const browser=await chromium.launch({executablePath:'/nix/store/fqriy9vihl23l4md56qgiks8z0d2xdlw-chromium-156.0.8078.79/bin/chromium',headless:true});
const page=await browser.newPage();const results=[];
try{for(const name of await readdir(dir)){
 if(!name.endsWith('.svg')||name.startsWith('pg-'))continue;
 await page.goto('file://'+dir+name);await page.evaluate(()=>document.fonts.ready);
 const result=await page.evaluate(()=>{const svg=document.querySelector('svg');const w=svg.viewBox.baseVal.width,h=svg.viewBox.baseVal.height;return [...document.querySelectorAll('text')].map(e=>{const b=e.getBBox();return {id:e.id,text:e.textContent,box:[b.x,b.y,b.width,b.height],outside:b.x<0||b.y<0||b.x+b.width>w||b.y+b.height>h};});});
 results.push({name,text:result,problems:result.filter(x=>x.outside)});
}
await writeFile(new URL('./art-checks.json',import.meta.url),JSON.stringify(results,null,2)+'\n');console.log(JSON.stringify(results.filter(x=>x.problems.length),null,2));
}finally{await browser.close();}
````

</details>

<details>
<summary>build/native/Cargo.toml</summary>

````toml
[package]
name = "vidni-v03b-audit"
version = "0.0.0"
edition = "2024"

[workspace]

[dependencies]
vidni-core = { path = "/home/dhilipsiva/projects/dhilipsiva/vidni/crates/vidni-core" }
vidni-media = { path = "/home/dhilipsiva/projects/dhilipsiva/vidni/crates/vidni-media" }
serde_json = "1.0.154"

[profile.dev.package."*"]
opt-level = 2
````

</details>

<details>
<summary>build/native/src/main.rs</summary>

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
 let dir=Path::new("/home/dhilipsiva/projects/dhilipsiva/vidni/examples/nibli-v03b-empty-places");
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

<details>
<summary>build/align_dtw.py</summary>

````python
import concurrent.futures,hashlib,json,os,subprocess
from pathlib import Path
P=Path(__file__).resolve().parents[1]
MODEL_SHA='a03779c86df3323075f5e796cb2ce5029f00ec8869eee3fdfb897afe36c6d002'
assert hashlib.sha256(Path(os.environ['VIDNI_WHISPER_MODEL']).read_bytes()).hexdigest()==MODEL_SHA
# V03B_VOICE=takes aligns the recorded narration; the default is the draft voice.
TAKES=os.environ.get('V03B_VOICE')=='takes'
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

<details>
<summary>build/prepare_timings.py</summary>

````python
"""Advisory phrase intervals from the exact synthetic audio's pinned DTW tokens.
Never verifies cues. Explicit recognition substitutions are evidence, not script edits.
"""
import json,os,re
from pathlib import Path
P=Path(__file__).resolve().parents[1]
# V03B_VOICE=takes prepares timings for the recorded narration; the default is the draft voice.
TAKES=os.environ.get('V03B_VOICE')=='takes'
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
substitutions={
 'long/draft/v03b-places-06/focus-1':('recorded is not stated',1,'as recognized as is; the scripted words are recorded as not stated.'),
 'long/draft/v03b-left-out-01/focus-1':("Bancary's Parcel a to Riverside",1,'Van carries recognized as one word.'),
 'long/draft/v03b-left-out-02/focus-1':('use review and coding',1,'reviewed encoding recognized as review and coding.'),
 'long/draft/v03b-some-02/focus-1':('dollar plays',1,'place recognized as plays.'),
 'long/draft/v03b-some-06/focus-2':('print is underscores',1,'as recognized as is.'),
 'long/draft/v03b-unstated-14/focus-2':('Parsal is no states one',1,"Parcel A's note recognized as Parsal is no."),
 'long/draft/v03b-rule-01/focus-1':('on the van',2,'The phrase occurs twice; the second mention names the list.'),
 'long/draft/v03b-rule-05/focus-1':('the role sits beside',1,'rule recognized as role.'),
 'long/draft/v03b-rule-06/focus-1':('parcel that is on the van list',1,'Parcel A recognized as parcel that.'),
 'long/draft/v03b-rule-09/focus-2':('Parcel be snow',1,"Parcel B's note recognized as Parcel be snow."),
 'long/draft/v03b-repair-05/focus-2':('ace no',1,"A's note recognized as ace no."),
 'long/draft/v03b-variation-01/focus-1':('nor receives parcel see from era',1,'Noor and Mira recognized as nor and era; C as see.'),
 'long/draft/v03b-closing-03/focus-1':('and I claim',1,'In a claim recognized as and I claim.'),
 'long/draft/v03b-closing-06/focus-1':('within or not',1,'with and, or, and not recognized as within or not; the highlight starts at with.'),
 'long/draft/v03b-repair-03/focus-1':('the variable and the destination position',1,'in recognized as and.'),
 'short/draft/v03b-short-story-01/focus-1':('toriver site',1,'to Riverside recognized as toriver site.'),
}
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
  duration=c['binding']['samples']/c['binding']['rate'];start=max(0,min(start,duration-.03));end=min(duration,max(end,start+.03))
  result[c['key']]={'audio':c['binding']['audio'],'start':round(start,4),'end':round(end,4),'phrase':c['phrase'],'recognized':heard,'tokens':tokens[i:j+1],'receipt':str(path.relative_to(P)),'reason':basis+' Boundaries are midpoints between adjacent lexical token centres; no uniform reading-speed estimate.'+note+' Advisory only.'}
  old=c.get('interval');old_start=old['start']/c['binding']['rate'] if old else None
  comparisons.append({'key':c['key'],'native_start':old_start,'dtw_start':start,'delta':None if old_start is None else round(start-old_start,3)})
((REVIEW/'advisory-overrides.json') if TAKES else (P/'build/advisory-overrides.json')).write_text(json.dumps(result,indent=2)+'\n')
(REVIEW/'timing-comparison.json').write_text(json.dumps(comparisons,indent=2)+'\n')
(REVIEW/'timing-unresolved.json').write_text(json.dumps(unresolved,indent=2)+'\n')
print('Prepared',len(result),'advisory timings. Unresolved:',json.dumps(unresolved,indent=2))
````

</details>

<details>
<summary>build/check_delivery.py</summary>

````python
"""Inspect the actual diagnostic MP4s, native receipts and caption timelines."""
import hashlib,json,math,os,re,subprocess,tomllib
from pathlib import Path
P=Path(__file__).resolve().parents[1]
# V03B_VOICE=takes inspects the recorded-voice review copies; the default is the draft voice.
VOICE='takes' if os.environ.get('V03B_VOICE')=='takes' else 'draft'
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
    probe=json.loads(run(['ffprobe','-v','error','-show_streams','-show_format','-of','json',str(video)]).stdout)
    vs=next(s for s in probe['streams'] if s['codec_type']=='video')
    au=next(s for s in probe['streams'] if s['codec_type']=='audio')
    assert vs['codec_name']=='h264' and [vs['width'],vs['height']]==size
    assert vs['avg_frame_rate']=='30/1' and vs['pix_fmt']=='yuv420p'
    assert au['codec_name']=='aac' and au['sample_rate']=='48000' and au['channels']==2
    assert abs(float(probe['format']['duration'])-timeline['total'])<.06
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

<details>
<summary>build/finalize_notes.py</summary>

````python
"""Write the synthetic-review record and the recipe archive into notes.md, after author.py.
Reads the measured receipts; safe to run again (it replaces what it wrote before)."""
import json
from pathlib import Path

P = Path(__file__).resolve().parents[1]
notes = (P / 'notes.md').read_text()
media = json.loads((P / 'build/review/media-checks.json').read_text())
assert media['all_passed']
cuts = {c['cut']: c for c in media['cuts']}
writing = json.loads((P / 'build/writing.json').read_text())
fixtures = json.loads((P.parents[2] / 'nibli/book/editorial/youtube-course/fixtures/V03b/parcel-results.json').read_text())
browser = json.loads((P / 'build/playground/receipt.json').read_text())
hear = (P / 'build/hear.log').read_text().strip().splitlines()[-1]
subs = (P / 'build/prepare_timings.py').read_text()
n_subs = subs[subs.index('substitutions={'):].split('\n}\n')[0].count("\n '")
chapters = (P / 'build/cues/full/long-draft.review.chapters.txt').read_text().strip()
clock = lambda t: f"{int(t // 60)}:{t % 60:06.3f}"
receipts = {c: json.loads((P / f'build/cues/full/{c}-draft.review.json').read_text()) for c in ('long', 'short')}
for c, r in receipts.items():
    assert all(e['display']['end'] - e['display']['start'] >= 90 and e['display']['cutoff'] is None for e in r['emphasis']), c
L, S = cuts['long'], cuts['short']

record = f'''<a id="synthetic-review"></a>
## Synthetic review delivery — 2026-11-21

| Cut | Review video | Runtime | Captions |
|---|---|---|---|
| Main · 1920×1080 | [Watch the main review](build/cues/full/long-draft.review.mp4) | {clock(L['timeline_seconds'])} | [SRT](build/cues/full/long-draft.review.en.srt) · [VTT](build/cues/full/long-draft.review.en.vtt) |
| Short · 1080×1920 | [Watch the Short review](build/cues/full/short-draft.review.mp4) | {clock(S['timeline_seconds'])} | [SRT](build/cues/full/short-draft.review.en.srt) · [VTT](build/cues/full/short-draft.review.en.vtt) |

Both videos visibly say **REVIEW COPY — HIGHLIGHT TIMING UNVERIFIED**. They use the
synthetic Piper voice and are diagnostic previews, not final exports. The main has
{writing['words']['long']:,} scripted words and the Short {writing['words']['short']}.

**Measured main chapters, synthetic voice** ([text file](build/cues/full/long-draft.review.chapters.txt)):

```text
{chapters}
```

**Highlights.** All {L['cues']} main and {S['cues']} Short highlights have advisory intervals
from the pinned token alignment of the exact synthetic clips; none is verified.
{n_subs} phrases use recorded recognition substitutions, listed in
`build/prepare_timings.py` (for example “Bancary's” for “Van carries”). A line's
opening phrase starts with the line, because a token time lags the onset. Every
highlight holds for at least three seconds with no scene or camera cutoff.

An independent check transcribed each review video's own audio with word timing
and matched every cued phrase near its highlight
([main](build/review/independent/long-timing.txt) ·
[Short](build/review/independent/short-timing.txt)). Every phrase is heard at its
highlight. Starts fall between 0.9 seconds before and 0.1 seconds after the
transcribed word onset. Of the two after it, `v03b-van-01` starts with its line,
0.24 seconds before the first word in the loudness envelope, and `v03b-rule-06`
starts at the onset of “Parcel”. A frame of every highlight was
inspected: each outline sits on the words being spoken. Outlines around code
tokens such as `$place` touch the adjacent bracket, as in Lesson 4.

**Media.** The [media checks](build/review/media-checks.json) pass full decoding,
exact MP4 hashes, H.264 at 30 fps, AAC stereo at 48 kHz and chapters. Main/Short
audio measures {L['integrated_lufs']:.2f}/{S['integrated_lufs']:.2f} LUFS and
{L['true_peak_dbtp']:.2f}/{S['true_peak_dbtp']:.2f} dBTP. The {L['captions']}/{S['captions']} caption cues are
ordered and stay below 20 characters per second (maxima
{L['max_caption_cps']:.2f}/{S['max_caption_cps']:.2f}).

**Other checks.** The [speech check](build/hear.log) reports: {hear.split(': ', 1)[1]}.
The course originality screen finds no shared 12-word window and no 6-word window
against the manuscript ([log](build/narration-originality.log)). The parcel
fixtures pass {fixtures['checks']} checks on both profiles; the bundled playground passes
{len(browser['checks'])} browser checks across {len(browser['captures'])} captures. `vidni validate` passes for the
assistant session.

**Revisions made while producing these copies.**

- Verdicts on a line followed by a proof view are outlined on the proof row's
  badge, so the camera does not move while the highlight holds; a moving camera
  slid the result badge under the next caption.
- Lines whose highlighted phrase came last were reordered or completed so the
  three-second hold fits inside the line, without added pauses.
- The Short was extended to {S['timeline_seconds']:.1f} seconds; its note line uses its own
  card, because the vertical camera could not reach the knowledge base in time.
- The explanation outlines measure `carries.destination(…)` as a whole, and
  `[given]` rows are measured without their trailing space.

| Cut | SHA-256 |
|---|---|
| Main | `{L['sha256']}` |
| Short | `{S['sha256']}` |

No ratification, recording, cue verification, release approval, upload or
posting was performed.

**Next.** The owner watches both review videos and either asks for changes or
ratifies both cuts (`vidni ratify`) and records the lines (`vidni record`). The
recorded-voice timing, review copies, the owner's confirmation of the highlights,
the final build and the publishing copy then follow Lesson 4's path.
'''

start = notes.index('<a id="synthetic-review"></a>')
end = notes.index('<a id="production-recipes"></a>') if '<a id="production-recipes"></a>' in notes else len(notes)
notes = notes[:start] + record + '\n'
archive = '<a id="production-recipes"></a>\n## Archived production recipes\n\n'
archive += ('`build/` is ignored by Git, so every helper is archived here. Restore each block to\n'
            'its named path inside this project, then run from the Vidni repository inside the\n'
            'pinned Nix shell, with `VIDNI_ASSISTANT=1` and `VIDNI_VOICES="$VIDNI_PINNED_VOICES"`:\n\n'
            '```sh\n'
            'python3 examples/nibli-v03b-empty-places/build/run_fixtures.py\n'
            'node examples/nibli-v03b-empty-places/build/capture_playground.mjs\n'
            'python3 examples/nibli-v03b-empty-places/build/author.py\n'
            'node examples/nibli-v03b-empty-places/build/check_art.mjs\n'
            './target/release/vidni validate examples/nibli-v03b-empty-places\n'
            './target/release/vidni cues propose examples/nibli-v03b-empty-places --voice draft\n'
            'cargo build --offline --manifest-path examples/nibli-v03b-empty-places/build/native/Cargo.toml --target-dir target\n'
            './target/debug/vidni-v03b-audit dump\n'
            'python3 examples/nibli-v03b-empty-places/build/align_dtw.py\n'
            'python3 examples/nibli-v03b-empty-places/build/prepare_timings.py\n'
            './target/debug/vidni-v03b-audit apply\n'
            './target/debug/vidni-v03b-audit frames\n'
            './target/release/vidni cues preview examples/nibli-v03b-empty-places --voice draft\n'
            'python3 examples/nibli-v03b-empty-places/build/check_delivery.py\n'
            './target/release/vidni hear examples/nibli-v03b-empty-places --draft\n'
            'python3 examples/nibli-v03b-empty-places/build/finalize_notes.py\n'
            '```\n\n'
            'The independent check uses `build/review/independent/compare.py`, `frames.py` and\n'
            '`envelope.py` on each review video\'s own audio and frames. Run the generation\n'
            'scripts only before owner revisions, or reconcile those revisions first.\n\n')
files = [('build/run_fixtures.py', 'python'), ('build/capture_playground.mjs', 'javascript'), ('build/author.py', 'python'),
         ('build/check_art.mjs', 'javascript'), ('build/native/Cargo.toml', 'toml'), ('build/native/src/main.rs', 'rust'),
         ('build/align_dtw.py', 'python'), ('build/prepare_timings.py', 'python'), ('build/check_delivery.py', 'python'),
         ('build/finalize_notes.py', 'python'), ('build/review/independent/compare.py', 'python'),
         ('build/review/independent/frames.py', 'python'), ('build/review/independent/envelope.py', 'python')]
for name, lang in files:
    archive += f'<details>\n<summary>{name}</summary>\n\n````{lang}\n' + (P / name).read_text().rstrip() + '\n````\n\n</details>\n\n'
(P / 'notes.md').write_text(notes + archive)
print('notes.md: synthetic-review record and', len(files), 'archived helpers')
````

</details>

<details>
<summary>build/review/independent/compare.py</summary>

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

<details>
<summary>build/review/independent/frames.py</summary>

````python
"""For every highlight in a review receipt: find the outline the video draws
(accent pixels new since the frame before it appears), check it is present on
its first and last display frames and gone on the frame after, and tile a crop
of each outline into contact sheets for a visual check."""
import json, os, subprocess, sys, textwrap
import numpy as np
from PIL import Image, ImageDraw, ImageFont

receipt, video, out = sys.argv[1:4]
os.makedirs(out, exist_ok=True)
d = json.load(open(receipt))
W, H = d['size']
FONT = '/nix/store/q5hppfd63s29wj66a14qwnf5fpbx0wdd-ibm-plex-1.1.0/share/fonts/truetype/IBMPlexSans-Medium.ttf'
font = ImageFont.truetype(FONT, 22)
small = ImageFont.truetype(FONT, 18)

cues = []
for e in d['emphasis']:
    s, t = e['display']['start'], e['display']['end']
    cues.append({'e': e, 'f': {'pre': s - 1, 'first': s, 'peek': s + 12, 'last': t - 1, 'after': t}})
wanted = sorted({n for c in cues for n in c['f'].values() if 0 <= n < d['frames']})
path = {n: f'{out}/f-{n:05d}.png' for n in wanted}
proc = subprocess.Popen(['ffmpeg', '-nostdin', '-v', 'error', '-i', video, '-f', 'rawvideo',
                         '-pix_fmt', 'rgb24', '-fps_mode', 'passthrough', '-'], stdout=subprocess.PIPE)
size = W * H * 3
keep = set(wanted)
n = 0
while keep:
    buf = proc.stdout.read(size)
    if len(buf) < size:
        break
    if n in keep:
        Image.frombuffer('RGB', (W, H), buf).save(path[n])
        keep.discard(n)
    n += 1
proc.stdout.close()
proc.kill()
assert not keep, f'frames not decoded: {sorted(keep)[:5]}'

cache = {}
def img(n):
    if n not in cache:
        cache[n] = np.asarray(Image.open(path[n]).convert('RGB')).astype(int)
    return cache[n]

def accent(a):
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    return (r > 170) & (g < 150) & (b < 120) & (r - g > 80)

tiles = []
for c in cues:
    e, f = c['e'], c['f']
    new = accent(img(f['peek'])) & ~accent(img(f['pre']))
    ys, xs = np.nonzero(new)
    name = e['key'].split('/', 2)[2]
    if len(xs) == 0:
        print(f"{name:<36} NO NEW OUTLINE FOUND")
        continue
    x0, x1, y0, y1 = xs.min(), xs.max(), ys.min(), ys.max()
    region = (slice(y0, y1 + 1), slice(x0, x1 + 1))
    count = {k: int(accent(img(n))[region].sum()) for k, n in f.items() if n in path}
    ref = count['peek']
    status = []
    if count['first'] < 0.6 * ref:
        status.append('not-yet-at-first-frame')
    if count['last'] < 0.6 * ref:
        status.append('gone-before-last-frame')
    if 'after' in count and count['after'] > 0.4 * ref:
        status.append('still-there-after-end')
    if count['pre'] > 0.4 * ref:
        status.append('already-there-before')
    secs = e['display']['start'] / d['fps']
    print(f"{name:<36} {int(secs // 60)}:{secs % 60:05.2f} box=({x0},{y0})-({x1},{y1}) px "
          f"pre={count['pre']} first={count['first']} peek={ref} last={count['last']} "
          f"after={count.get('after', '-')} {' '.join(status) or 'ok'}")
    # Crop with context.
    mx, my = 320, 170
    cx0, cy0 = max(0, x0 - mx), max(0, y0 - my)
    cx1, cy1 = min(W, x1 + mx), min(H, y1 + my)
    crop = Image.open(path[f['peek']]).convert('RGB').crop((cx0, cy0, cx1, cy1))
    crop.thumbnail((900, 420))
    tile = Image.new('RGB', (920, 420 + 110), (24, 24, 30))
    tile.paste(crop, ((920 - crop.width) // 2, 0))
    dr = ImageDraw.Draw(tile)
    dr.text((10, 425), f"{int(secs // 60)}:{secs % 60:05.2f}  {name}  phrase: \"{e['phrase']}\"",
            fill=(255, 200, 80), font=font)
    for i, ln in enumerate(textwrap.wrap(e['spoken'], 95)[:3]):
        dr.text((10, 455 + i * 24), ln, fill=(220, 220, 220), font=small)
    tiles.append(tile)

per = 6
for k in range(0, len(tiles), per):
    group = tiles[k:k + per]
    sheet = Image.new('RGB', (2 * 920 + 10, 3 * 530 + 20), (0, 0, 0))
    for i, t in enumerate(group):
        sheet.paste(t, ((i % 2) * 930, (i // 2) * 540))
    sheet.save(f'{out}/sheet-{k // per + 1:02d}.png')
print('sheets', (len(tiles) + per - 1) // per)
````

</details>

<details>
<summary>build/review/independent/envelope.py</summary>

````python
"""Loudness envelope around a highlight start, with whisper's DTW word marks."""
import json, re, sys, wave
import numpy as np

wav, asr, receipt = sys.argv[1:4]
keys = sys.argv[4:]
w = wave.open(wav)
sr = w.getframerate()
x = np.frombuffer(w.readframes(w.getnframes()), dtype=np.int16).astype(float) / 32768
a = json.load(open(asr))
marks = []
for seg in a['transcription']:
    for t in seg['tokens']:
        if t['t_dtw'] >= 0 and not t['text'].startswith('[_'):
            marks.append((t['t_dtw'] / 100, t['text']))
d = json.load(open(receipt))
for e in d['emphasis']:
    if e['key'].split('/', 2)[2] not in keys:
        continue
    s = e['line_start'] + e['interval']['start'] / e['binding']['rate']
    print(f"== {e['key']} '{e['phrase']}' start {s:.3f}\n   {e['spoken']}")
    for t in np.arange(s - 0.6, s + 0.5, 0.03):
        seg = x[int(t * sr):int((t + 0.03) * sr)]
        db = 20 * np.log10(np.sqrt((seg ** 2).mean()) + 1e-9)
        m = ' '.join(txt for (tm, txt) in marks if t <= tm < t + 0.03)
        cue = ' <== START' if t <= s < t + 0.03 else ''
        print(f"   {t:8.2f} {db:6.1f} {'#' * max(0, int((db + 60) / 1.5)):<42}{m}{cue}")
````

</details>

<details>
<summary>build/review/recorded-voice/recognition-substitutions.json</summary>

````json
{
  "long/takes/v03b-van-02/focus-1": ["each node", 1, "The recognizer writes node for note."],
  "long/takes/v03b-van-03/focus-1": ["to reverse side", 1, "The recognizer splits Riverside into reverse side."],
  "long/takes/v03b-places-02/focus-5": ["the router", 1, "The last role in the list is recognized as the router."],
  "long/takes/v03b-places-03/focus-3": ["and reverse side", 1, "The recognizer splits Riverside into reverse side."],
  "long/takes/v03b-places-04/focus-1": ["that no treats", 1, "Note reads is transcribed across the word boundary as no treats."],
  "long/takes/v03b-places-05/focus-2": ["and the root", 1, "The recognizer spells route as root."],
  "long/takes/v03b-left-out-01/focus-1": ["van carries parcel A to reverse side", 1, "The recognizer splits Riverside into reverse side."],
  "long/takes/v03b-some-06/focus-1": ["to reverse side", 1, "The recognizer splits Riverside into reverse side."],
  "long/takes/v03b-unstated-05/focus-1": ["2 underscore", 1, "The recognizer writes the numeral 2 for to."],
  "long/takes/v03b-unstated-08/focus-1": ["dollar plays", 1, "The recognizer spells place as plays."],
  "long/takes/v03b-rule-01/focus-1": ["on the van", 2, "The second mention names the list after the word called."],
  "long/takes/v03b-rule-05/focus-1": ["the rules its besides", 1, "The recognizer joins parts of rule sits and adds an s to beside."],
  "long/takes/v03b-rule-09/focus-2": ["parcel base note", 1, "The recognizer spells B's as base."],
  "long/takes/v03b-repair-01/focus-1": ["the variable for the destination", 1, "The recognizer supplies the for the article before variable."],
  "long/takes/v03b-repair-02/focus-2": ["If the van carries out the parcel there", 1, "The recognition inserts out the between carries and parcel."],
  "long/takes/v03b-repair-05/focus-1": ["sides the repaired rule", 1, "The recognizer writes sides for cites."],
  "long/takes/v03b-repair-05/focus-2": ["A is not", 1, "The recognizer writes A is not for A's note."],
  "long/takes/v03b-empty-note-01/focus-1": ["empty parenthesis", 1, "The recognizer uses the singular spelling."],
  "long/takes/v03b-empty-note-02/focus-3": ["the claim with a variable", 1, "The recognizer supplies the for the article before claim."],
  "long/takes/v03b-variation-01/focus-1": ["no receives partial C from Mira", 1, "The recognizer writes no for Noor and partial for Parcel."],
  "short/takes/v03b-short-story-01/focus-1": ["to reverse side", 1, "The recognizer splits Riverside into reverse side."],
  "short/takes/v03b-short-story-02/focus-1": ["leaves the destination of", 1, "The recognizer writes of for off just before a claim."],
  "short/takes/v03b-short-story-05/focus-1": ["The note says reverse side", 1, "The recognizer splits Riverside into reverse side."]
}
````

</details>

<details>
<summary>build/native/src/bin/recorded-review-geometry.rs</summary>

````rust
use serde_json::json;
use std::{fs, path::Path};
use vidni_core::{release::Voice, validate, voices};
use vidni_media::build::{self, Setup};

fn main() -> Result<(), String> {
    let dir = Path::new("examples/nibli-v03b-empty-places").canonicalize().map_err(|e| e.to_string())?;
    let script = fs::read_to_string(dir.join("vidni.toml")).map_err(|e| e.to_string())?;
    let project = validate::check(&script, Some(&dir)).map_err(|e| format!("{e:?}"))?;
    let setup = Setup::find(&project, &dir)?;
    let pack = voices::find(&project.voice.draft, voices::store().as_deref())?;
    for cut in &project.cuts {
        let plan = build::plan_with_review(&project, &dir, cut, Voice::Takes, pack.as_ref(), &setup, true)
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
        let dest = dir.join(format!("build/review/recorded-voice/{}-output-boxes.json", cut.id));
        fs::write(dest, serde_json::to_vec_pretty(&probes).unwrap()).map_err(|e| e.to_string())?;
        println!("{}: {} output-frame measurements", cut.id, probes.len());
    }
    Ok(())
}
````

</details>

<details>
<summary>build/review/recorded-voice/check_encoded.py</summary>

````python
"""Check the actual encoded audio and measured outlines in one recorded review cut."""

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
project = review.parents[2]
cut = sys.argv[1]
video = project / f"build/cues/full/{cut}-takes.review.mp4"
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
            assert kept.getframerate() == 3 * rate and kept.getnchannels() == 1
            pcm = np.frombuffer(kept.readframes(kept.getnframes()), dtype="<i2").astype(np.float32)
        reference = resample_poly(pcm, 1, 3)
        anchor = round(line["start"] * rate)
        pieces = [(Path(line["wav"]).parent.name, 0, len(reference))]
        for cue in by_line[line["k"]]:
            interval = cue["interval"]
            pieces.append((cue["key"], round(interval["start"] / 3), round(interval["end"] / 3)))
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

<details>
<summary>build/review/recorded-final/final_checks.py</summary>

````python
"""Verify a final MP4 against the recorded review. Run inside Vidni's Nix shell."""

import hashlib
import json
import math
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

import numpy as np


report_dir = Path(__file__).resolve().parent
project = report_dir.parents[2]
built = project / "build/final"
review_data = report_dir.parent / "recorded-voice"
variant = sys.argv[1]
assert variant in {"long", "long.captioned", "short"}
cut = variant.split(".")[0]
video = built / f"{variant}.mp4"
review = project / f"build/cues/full/{cut}-takes.review.mp4"


def read_json(path):
    return json.loads(path.read_bytes())


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def probe(path):
    return json.loads(subprocess.check_output([
        "ffprobe", "-v", "error", "-show_streams", "-show_format", "-show_chapters", "-of", "json", str(path)
    ]))


def ffmpeg(path, *args):
    return ["ffmpeg", "-nostdin", "-v", "error", "-xerror", "-threads", "4", "-i", str(path), *args]


def audio_hash(path):
    return subprocess.check_output(ffmpeg(path, "-map", "0:a:0", "-c:a", "pcm_s16le",
                                          "-f", "hash", "-hash", "sha256", "-"), text=True).strip()


def orange(rgb):
    red, green, blue = np.moveaxis(rgb.astype(np.int16), -1, 0)
    return (red > 165) & (red-green > 75) & (green < 155) & (blue < 125)


def inspect_review_label(encoded_frames):
    # Vidni draws the diagnostic text at x=12 inside a full-width 39-pixel band.
    filters = ["-map", "0:v:0", "-vf", "crop=560:40:0:0,scale=280:20", "-pix_fmt", "rgb24",
               "-fps_mode", "passthrough", "-f", "rawvideo"]
    positive = subprocess.check_output(ffmpeg(review, *filters, "-frames:v", "1", "-"))
    glyphs = orange(np.frombuffer(positive, np.uint8).reshape(20,280,3))
    assert glyphs.sum() > 250, "The diagnostic reference label must be present"
    frame_bytes = glyphs.size * 3
    measured = 0
    maximum = 0
    with subprocess.Popen(ffmpeg(video, *filters, "-"), stdout=subprocess.PIPE) as proc:
        for chunk in iter(lambda: proc.stdout.read(frame_bytes * 48), b""):
            frames = np.frombuffer(chunk, np.uint8).reshape(-1,20,280,3)
            coverage = orange(frames[:,glyphs]).mean(axis=1)
            maximum = max(maximum, float(coverage.max()))
            measured += len(frames)
        assert proc.wait() == 0
    assert measured == encoded_frames and maximum < .5, (measured, encoded_frames, maximum)
    return {"frames_checked": measured, "maximum_review_glyph_fraction": round(maximum, 4)}


def samples(receipt, encoded_frames):
    geometry = read_json(review_data / f"{cut}-output-boxes.json")
    by_frame = defaultdict(list)
    by_key = {}
    for g in geometry:
        if g["frame"] < encoded_frames:
            by_frame[g["frame"]].append((g["key"], "visible", g["boxes"]))
            by_key[g["key"], g["frame"]] = g["boxes"]
    for cue in receipt["emphasis"]:
        start = cue["display"]["start"]
        end = min(cue["display"]["end"], encoded_frames)
        if start > 0:
            by_frame[start-1].append((cue["key"], "before", by_key[cue["key"], start]))
        if end < encoded_frames:
            by_frame[end].append((cue["key"], "after", by_key[cue["key"], end-1]))
    return by_frame


def outline_fractions(path, by_frame, size):
    width, height = size
    selected = sorted(by_frame)
    # A balanced expression keeps the select filter within its parser depth.
    terms = [f"eq(n,{frame})" for frame in selected]
    while len(terms) > 1:
        terms = [f"({terms[i]}+{terms[i+1]})" if i+1 < len(terms) else terms[i]
                 for i in range(0, len(terms), 2)]
    args = ffmpeg(path, "-map", "0:v:0", "-vf", f"select='{terms[0]}'", "-pix_fmt", "rgb24",
                  "-fps_mode", "passthrough", "-f", "rawvideo", "-")
    result = {}
    with subprocess.Popen(args, stdout=subprocess.PIPE) as proc:
        for frame in selected:
            data = proc.stdout.read(width * height * 3)
            rgb = np.frombuffer(data, np.uint8).reshape(height, width, 3)
            for key, stage, boxes in by_frame[frame]:
                fractions = []
                for x, y, w, h in boxes:
                    l, t = math.floor(x), math.floor(y)
                    r, b = math.ceil(x+w), math.ceil(y+h)
                    sides = [rgb[t,l+3:r-2], rgb[b,l+3:r-2], rgb[t+2:b-1,l+1], rgb[t+2:b-1,r-1]]
                    fractions.extend(float(orange(side).mean()) for side in sides)
                result[key, frame, stage] = np.asarray(fractions)
        assert proc.stdout.read(1) == b"" and proc.wait() == 0
    return result


def verify_outlines(receipt, encoded_frames):
    by_frame = samples(receipt, encoded_frames)
    reviewed = outline_fractions(review, by_frame, receipt["size"])
    final = outline_fractions(video, by_frame, receipt["size"])
    results = []
    for (key, frame, stage), values in final.items():
        diff = float(np.abs(values-reviewed[key, frame, stage]).max())
        if stage == "visible":
            assert values.min() >= .87, (key, frame, values)
        assert diff <= .2, (key, frame, stage, diff)
        results.append({"cue":key, "frame":frame, "sample":stage, "weakest_edge":round(float(values.min()),4),
                        "max_edge_fraction_difference":round(diff,4)})
    return results


receipt = read_json(review.with_suffix(".json"))
assert digest(review) == receipt["sha256"]
lock = read_json(project / "cues.lock")
for cue in receipt["emphasis"]:
    assert lock["entries"][cue["key"]] == {"binding": cue["binding"], "interval": cue["interval"]}
timeline = read_json(built / f"{cut}.timeline.json")
assert timeline == read_json(review_data / f"{cut}-timeline.json")
for suffix in ("en.srt", "en.vtt"):
    assert (built / f"{cut}.{suffix}").read_bytes() == review.with_suffix("."+suffix).read_bytes()
data = probe(video)
vs = next(s for s in data["streams"] if s["codec_type"]=="video")
au = next(s for s in data["streams"] if s["codec_type"]=="audio")
frames = int(vs["nb_frames"])
assert int(probe(review)["streams"][0]["nb_frames"]) == frames
assert vs["codec_name"] == "h264" and [vs["width"],vs["height"]] == receipt["size"]
assert vs["pix_fmt"] == "yuv420p" and vs["avg_frame_rate"] == "30/1"
assert au["codec_name"] == "aac" and au["sample_rate"] == "48000" and au["channels"] == 2
duration = float(data["format"]["duration"])
assert abs(duration-receipt["duration"]) <= .001 and audio_hash(video) == audio_hash(review)
levels = subprocess.run(["ffmpeg", "-nostdin", "-hide_banner", "-nostats", "-i", str(video), "-vn", "-af",
                         "loudnorm=I=-14:TP=-2:LRA=11:print_format=json", "-f", "null", "-"],
                        stderr=subprocess.PIPE, text=True, check=True).stderr
loud = json.loads(levels[levels.rfind("{"):levels.rfind("}")+1])
lufs, peak = float(loud["input_i"]), float(loud["input_tp"])
assert -14.8 <= lufs <= -13.2 and peak <= -1.5
chapters = [(float(c["start_time"]),c["tags"]["title"]) for c in data["chapters"]]
if cut == "long":
    chapter_text = "".join(f"{int(s)//60}:{int(s)%60:02} {t}\n" for s,t in chapters)
    assert len(chapters)==10 and all(s==int(s) for s,_ in chapters)
    assert chapter_text == (built/"long.chapters.txt").read_text()
else:
    assert not chapters
label = inspect_review_label(frames)
outlines = verify_outlines(receipt, frames)
report = {"file":video.name, "sha256":digest(video), "review_sha256":receipt["sha256"], "seconds":duration,
          "size":receipt["size"], "frames":frames, "lufs":lufs, "true_peak_dbtp":peak,
          "identical_decoded_pcm":True, "identical_caption_sidecars":True, "identical_line_timeline":True,
          "captions":sum(len(s["cues"]) for s in timeline["sentences"]), "chapters":chapters,
          "review_label_scan":label, "cues":len(receipt["emphasis"]), "outline_checks":outlines}
(report_dir/f"{variant}-checks.json").write_text(json.dumps(report,indent=2)+"\n")
print(video.name, duration, "s,", lufs, "LUFS,", len(outlines), "outline comparisons, label scan", label)
````

</details>
