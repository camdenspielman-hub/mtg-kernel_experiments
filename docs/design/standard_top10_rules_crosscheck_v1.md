# Rules cross-check of the Standard top-10 decks (v1)

This file is the work plan from the read-only cross-check of all 141 mainboard cards (8 finder/verifier pairs plus an identity-hazard sweep and an interaction matrix). It compares the engine with the Comprehensive Rules (effective 2026-11-06), the oracle text and 374 Scryfall rulings, and XMage source at magefree/mage 3559c758. The lead's rulings come first; the synthesis follows unchanged.

## Lead rulings (2026-12-13)

1. Fix lanes W, T, R1 and R2 start now from the commit that adds this file. Lane P (X06) waits for its design gate. A read-only design review runs first. The target is option (a), a real payment window, because the user asked for 1:1 accuracy.
2. X02: use option A (`trigger.rs` only). The lane must prove with a test that `event_history` keeps the events the first-end-step check needs (residual risk 5). If it does not, switch to option B and report.
3. X01: `object.v4.is_token` is authoritative. Delete the consistency `Err` and the whitelist that 0296a33 added. Sweep the reads of `def.is_token` / `CARD_DEFS[..].is_token` on paths these decks reach (residual risk 3), and fix the ones that are wrong.
4. R1 also sweeps the producers that bind by ObjectId only (`ResolvedSetEffect`, `object_ids.contains`) and the raw `plus1_plus1` writes, D5 included. These are rules corrections even where these decks never reach them.
5. Test lanes X1-X6 start now. Each edits only its own test file. A test that fails because of a known X bug stays in the file, marked `#[ignore = "xcheck Xnn: fixed on lane/xc-<lane>"]`, and is un-ignored when that lane merges. A test that fails because of a new bug stays in the file, marked `#[ignore = "xcheck NEW-<lane>-<n>: <one line>"]`, and is reported with its root cause. New bugs go to a follow-up fix lane.
6. Q1 (does Tidebinder countering warp's own delayed trigger remove the creature's abilities?): no test asserts either answer until a judge ruling. The engine's current behaviour stays.
7. D1-D4 and D6 are deferred and do not block training. D2 (the shockland "as enters" choice is made after the land is on the battlefield) changes the decision flow for every catalog, so it gets its own design review later.
8. A second read-only discovery round covers residual risks 2 and 3: the named untraced pairs, and sweeps for the systemic patterns.
9. The counters in residual risk 9 go into the soak harness in a later round.

---

# Cross-check synthesis: card-interaction work plan for the ten December 2026 Standard decks

The plan is read-only and comes from 8 finder/verifier pairs that reviewed all 141 mainboard cards and all 374 rulings. Engine references are to `/home/user/lanes/xcheck/mtg-kernel` at e1c4414 unless a line says otherwise. I checked several fix sites myself: `trigger.rs:2066-2090` and `6974-7021`, `engine.rs:600-690` and `2851-2863`, `effect.rs:21040-21145` and `26525-26560`, `eternal_cube_c4b_v1.rs:1003-1019`, `mana.rs:273-278`, `395-420` and `1440-1470`, `e3.rs:2795-2814`, and `eternal_pauper_pf2a_v1.rs:454-466`. I also checked the in-flight branch diffs (lane/w16, w16b, soak, encode, encfill, train, web).

## 0. Summary

- **12 confirmed or traced engine bugs** (X01-X12), 4 deferred model deviations (D1-D4), and 1 hardening item (D6).
- **52 test gaps** (TG-01 to TG-52). For each of them the engine reads correct, but a ruling or branch these decks use has no test.
- **3 findings refuted** (Appendix A) and **1 open rules question** (Q1, Appendix B).
- **Training should stay on hold until X01-X05 are fixed with tests.**
  - X01 halts episodes. The Boros Momo mirror in soak already hit it.
  - X02 and X03 silently change who wins the board, and an agent can exploit both.
  - X04 adds a trap action to every Dimir Reanimator game that has Cavern on the battlefield.
- **None of the new bugs is the Deceit/Spider-Man name-keyed class.** Every batch searched for name-keyed side tables. All copy hooks they found key on `card_def`, links or zone-change counts. The closest relative is X01: token identity is read from the card definition instead of the object.

### Ranked findings (severity × frequency in games between these decks)

| Rank | ID | Kind | Sev | Frequency | Cards / matchups | Verification | Lane |
|---|---|---|---|---|---|---|---|
| 1 | X01 | bug (halt) | high | common | Sage of the Skies token + Torch the Tower (boros-momo; soak already hit it); Q copy + Torch (jund); Three Steps Ahead token + Requiting Hex (dimir-control); Uldaros copy + Hex (dimir-reanimator) | CONFIRMED (H3-01, B6-01) plus verifier extensions | T |
| 2 | X02 | bug | high | common, and agent-exploitable | Warp creatures (Nova Hellkite, Starfield Shepherd, Quantum Riddler, Mightform Harmonizer) × The Wondrous Wasp / Tishana's Tidebinder | CONFIRMED by 5 finders | W |
| 3 | X03 | bug | high | common | Sage of the Skies × No More Lies, Countersculpt, Three Steps Ahead, We Say Thee Nay!, Jeskai Revelation (bounce) | CONFIRMED (IH-03, B6-03) | T |
| 4 | X04 | bug | medium | common in dimir-reanimator | Cavern of Souls (dr 2, mg 1) × Deceit (dr 4) | CONFIRMED (H8-02) plus traced verifier finding M1 | T |
| 5 | X05 | bug | medium | occasional | Map explore (Get Lost, Restless Anchorage, Spyglass Siren) × Michelangelo (selesnya vs azorius-control or 4c) | CONFIRMED (B7-01) | R1 |
| 6 | X06 | bug | medium | uncommon; floating mana in response works around it | No More Lies, We Say Thee Nay!, Theorix Charm, Ward {2} (Emeritus) × Treasure, Springleaf Drum, Gene Pollinator | CONFIRMED (B1-02) plus verifier scope | P (design gate) |
| 7 | X07 | bug | med-low | uncommon | Seam Rip leaving with Meltstrider's Resolve exiled under it (selesnya mirror, selesnya vs azorius) | verifier-traced (C7-M1); I spot-checked `effect.rs:21051` | R1 |
| 8 | X08 | bug | low | rare | Escape Tunnel × Wasp/Tidebinder | CONFIRMED (B4-02) | R2 |
| 9 | X09 | bug | low | rare | Captain James T. Kirk +1/+0 × same-turn bounce and recast (Nurturing Pixie) | CONFIRMED (B6-04) | R1 |
| 10 | X10 | bug | low | very rare | Map explore with an empty library; a test asserts the wrong value | CONFIRMED (B1-01, B7-02, H8-01) | R1 |
| 11 | X11 | bug | low | ~zero in these decks | Summon: Esper Maduin exiled by Seam Rip or Pinnacle Starcage, then returned as the sorcery Esper Origins | CONFIRMED (IH-04, H1-02, B4-03) | R2 |
| 12 | X12 | bug (fidelity) | low | no game action found | An Enduring return of a Spider-Man copy keeps creature subtypes | verifier notes (IH-07, H8-06, C8-M3); not independently re-verified | T |
| — | D1-D4, D6 | deviations | low | zero or not observable | Sackville "another", shockland as-enters, Bitter Triumph as an alternative cost, teamwork as an alternative cost, a legacy-combat guard | see §2.7 | deferred |

Test-gap priority tiers, with details in §2.6:
- **P1: cross-card cases of the Deceit class, or high frequency.** TG-01 to TG-05, TG-08, TG-09, TG-12, TG-15, TG-16, TG-20, TG-29, TG-34, TG-35, TG-36, TG-39, TG-40.
- **P2:** all others.
- **P3: lowest value.** TG-17, TG-28, TG-30, TG-33, TG-46, plus the Gloomlake/Sewers part of TG-29.

---

## 1. Preconditions for parallel lanes

1. **Base every fix lane on the integration branch after lane/w16 and lane/w16b merge.** Those lanes edit `src/event.rs:10218` (`materialize_zone_change_v1`, where R2 works) and `src/trigger.rs:5520` (Lane W's file). They also edit `spell_costs_v1.rs`, `standard_cast_convoke.rs`, `eternal_cube_c7c_v1.rs`, `eternal_legacy_e8a_v1.rs` and `popular_w16_v1.rs`, and no lane below touches those.
2. **lane/soak 0296a33 edits `engine.rs` `bargain_candidates` (14460-14472).** That is X01's site, and its fix is incomplete because it misses `create_token_copy` tokens. Choose one:
   - Lane T supersedes it. T cherry-picks soak's test `torch_the_tower_bargains_a_resolved_permanent_spell_copy` (`tests/eternal/popular_w13_v1.rs`, +42 lines) and soak drops its `engine.rs` hunk.
   - Soak lands first and T rebases.
3. **lane/encfill edits `src/popular_w14_v1.rs`,** so D1 (Sackville) waits for it.
4. **`tests/eternal_integration.rs` is the only file every lane would touch** (`#[path]`/`mod` registration). Before lanes branch, the lead commits the registrations for all new test files below as empty stubs, each starting with `#![cfg(feature = "popular-202612-fixtures")]` like `tests/eternal/popular_w13_v1.rs:3`.
5. **Review gates (per AGENTS.md):**
   - X06 changes the payment model and needs a design review before any code.
   - X02 has two fix options (§2.1); the lead picks one at design review.
   - All lanes need a result review before training resumes.
   - Soak (task #14) should run again after the fixes land.
6. **Lane rule:** a lane edits only its listed files. If a test in a test-only lane fails, report it to the owning lane; do not fix `src/` in the test lane.

### Lane / file matrix (no file appears in two parallel lanes)

| Lane | Findings | Files it may edit | Depends on |
|---|---|---|---|
| **W** warp | X02 | `src/trigger.rs`; new `tests/eternal/xcheck_warp_v1.rs` | w16 merge |
| **T** copy/token identity + Cavern | X01, X03, X04, X12 | `src/engine.rs` (2851-2863, 3245-3258, 14420-14470, 39770-39800, ~43060-43070, ~20100-20125/20693-20735 only if needed); `src/eternal_cube_c4b_v1.rs`; `src/legend_rule_v1.rs`; `src/eternal_cube_c8b_v1.rs`; `src/mana.rs`; `src/eternal_cards_v1/e3.rs`; new `tests/eternal/xcheck_copy_identity_v1.rs` and `tests/eternal/xcheck_cavern_v1.rs` | soak decision (item 2) |
| **R1** resolution effects | X05, X07, X09, X10 (+D5) | `src/effect.rs`; `src/banishing_light_v1.rs`, `src/linked_aura_return_v1.rs`, `src/linked_aura_operation_v1.rs` (only if X07 needs them); `tests/pauper/affinity_wildfire_value.rs`; new `tests/eternal/xcheck_resolution_v1.rs` | none |
| **R2** zone entry and rule effects | X08, X11 | `src/event.rs`; `src/eternal_pauper_pf2a_v1.rs`; new `tests/eternal/xcheck_zone_entry_v1.rs` | w16 merge |
| **P** noncast payment window | X06 | `src/effect.rs` (15216-15331, 17595-17770), `src/mana.rs`, `src/engine.rs` | runs **after** T and R1 merge; design gate |
| **X1-X6** test-only | TG-01 to TG-52 | one new test file each (§2.6) | X1 TG-03 subtype assert after T; X1 TG-07 after w16 merge; X5 TG-39 explore part after R1 |

T's Cavern work (X04) shares `engine.rs` with the rest of T. Do it inside T, after X01 and X03. If the lead accepts disjoint hunks in `engine.rs` (the Cavern hunks are thousands of lines from the others), it can be a sixth parallel lane, T2.

---

## 2. Fix lanes

### 2.1 Lane W: warp's end-step exile (X02)

**X02. Warp exile is lost under ability loss and is not one-shot.**

Source IDs: IH-01, IH-02, IH-05, H1-01, H1-03 (warp part), H2-M1, B4-01, C4-M1, B6-02, C6-M2.

**Cards:** Nova Hellkite (boros-momo 4), Starfield Shepherd (azorius-momo 4, boros-momo 4), Quantum Riddler (azorius-momo 4), Mightform Harmonizer (mono-green 4). Ability-loss sources: The Wondrous Wasp (azorius-momo 2, dimir-midrange 1) and Tishana's Tidebinder (dimir-midrange 2).

**Expected:**
- **CR 702.185a:** warp is two static abilities of the spell, one of which creates a delayed trigger: "exile the permanent this spell becomes at the beginning of the next end step."
- **CR 603.7c:** a delayed trigger "still affects it even if the object changes characteristics." Losing all abilities does not stop the exile.
- **CR 603.7b:** it triggers only once, at the next end step. If that trigger is countered or skipped, warp never exiles the creature later.
- The owner may cast the card from exile after that turn.

**Engine:**
- **Warp is only a printed trigger.** The exile is the printed `WARP_EXILE_TRIGGER` (`trigger.rs:2067-2070`, `BeginningEndStepAfterWarp`). It is listed at `trigger.rs:2638` (Hellkite), `popular_w13_v1.rs:229` (Shepherd), `eternal_legacy_e5b_v1.rs:824` (Riddler), `popular_w11_v1.rs:1011` (Harmonizer), and also `popular_w01_v1.rs:265` and `eternal_legacy_e7a_v1.rs:1089`.
- **Ability loss drops it.** The printed loop at `trigger.rs:6338-6343` skips it when `!printed_abilities_active` (`continuous_characteristics_v1.rs:308-314`). That function goes false for the Wasp (chained at `continuous_characteristics_v1.rs:137-141` → `eternal_cube_c7c_v1.rs:743-761`). It also goes false for Tidebinder (`standard_creatures_v1.rs:356-371`, set at `646-720`).
- **The match is not one-shot.** The matcher at `trigger.rs:7535-7537` fires on every `BeginningEndStep` while `v4.warped_v1` is set. That flag is set at `engine.rs:32962` and cleared only by a zone change (`state.rs:516`, `531-540`).
- **Effect:** while the Wasp or Tidebinder stays, the creature is a vanilla permanent. Once its abilities return, the engine exiles it at the next end step of either player, with a fresh LaterTurn permission (`effect.rs:24705-24735`).
- **Correction to B6-02's note:** the creature is not kept "permanently as a 4/6 flier"; the engine exiles it after the Wasp leaves.
- **The engine already handles this right for unearth.** `trigger.rs:6974-7021` collects the exile for objects without abilities, and `first_unearth_end_step` (`trigger.rs:2074-2089`) keeps it one-shot.

**XMage:** `Mage/src/main/java/mage/abilities/keyword/WarpAbility.java:182-196`. `WarpAbilityWatcher` adds a game-level `AtTheBeginOfNextEndStepDelayedTriggeredAbility`. That matches the CR.

**Frequency:** common. There are 8 warp creatures each in azorius-momo and boros-momo, and 4 in mono-green. Tidebinder countering an ETB or landfall trigger of a warped creature is that card's natural play. There is also a one-deck exploit: azorius-momo warps its own Riddler for {1}{U}, then flashes its own Wasp at it. The engine keeps a 4/6 body for 4 mana and delays the exile until the Wasp leaves.

**Tests** (`tests/eternal/xcheck_warp_v1.rs`, helpers as in `tests/eternal/popular_w13_v1.rs`: `put`, `pool`, `cast_untargeted`, `settled_choosing_nothing`, `to_opponents_main_phase`, `zone`):
1. **Self-Wasp.** P0 main 1 with Islands. Warp-cast Quantum Riddler for {1}{U}; settle its draw; assert `v4.warped_v1`. Cast The Wondrous Wasp ({1}{U}) targeting Riddler and settle. Advance to P1's main. Assert `zone(riddler) == Exile`. On P0's next turn Riddler is castable from exile for {3}{U}{U}.
2. **Tidebinder on landfall.** P0 (mono-green) warps Mightform Harmonizer for {2}{G} and plays a Forest. With the landfall trigger on the stack, P1 flashes Tidebinder targeting it and it resolves. Advance past P0's end step. Assert Harmonizer is in exile and P0 has a LaterTurn cast permission.
3. **Wasp in combat.** P0 warps Nova Hellkite for {2}{R}, the ETB pings, and Hellkite attacks. In declare attackers, P1 flashes the Wasp targeting Hellkite. Assert Hellkite is exiled at P0's end step.
4. **One-shot (clean repro without the ability-loss question).** P0 warps Starfield Shepherd. At P0's end step, with the warp trigger on the stack, P1 casts Tidebinder targeting it, and P1 sacrifices or kills Tidebinder in response to Tidebinder's ETB. The trigger is still countered (Tidebinder ruling). Advance through P1's end step and P0's next end step. Assert the Shepherd stays on the battlefield and no LaterTurn permission is created.
5. **Ability loss then recovery.** Repeat test 1, then move the Wasp to the graveyard on turn N+1. Assert nothing changes: Riddler was already exiled on turn N.
6. **Regression.** The existing warp tests at `tests/eternal/popular_w01_v1.rs:703`, `popular_w13_v1.rs:1307/1642/2303` (Daydream on a warped Shepherd), `popular_w11_v1.rs:528/584` and `eternal_legacy_e5b_v1.rs:2934` still pass.

**Likely fix, option A (`trigger.rs` only; recommended):**
- (a) Generalize `first_unearth_end_step` into a "first end step since this incarnation entered the battlefield" helper, and require it in the `BeginningEndStepAfterWarp` arm (`trigger.rs:7535-7537`). That makes the trigger one-shot under CR 603.7b.
- (b) In the delayed block (`trigger.rs:6974-7021`), also collect battlefield objects with `v4.warped_v1` whose printed abilities are inactive (and phased warped objects). Gate them with the same first-end-step check and push `delayed_trigger(source, controller, EffectOp::WarpExileBoundObject{..})`, exactly as for unearth. Each object then has exactly one path: printed when its abilities are active, delayed otherwise.

**Option B (cleaner, more files):** remove `WARP_EXILE_TRIGGER` from the six printed tables and always create the delayed trigger in the delayed block. This matters only for Q1 (Appendix B). Option A depends on `event_history` keeping one turn of events, the same assumption unearth makes.

### 2.2 Lane T: copy/token identity and Cavern (X01, X03, X04, X12)

**X01. Bargain, blight and collect-evidence halt on token copies of nontoken cards.**

Source IDs: H3-01, B6-01, H3-04, C3-M1, C3-M3, C3-M4, C6-M1.

**Cards:** Torch the Tower (jund 4, boros-momo 4), Requiting Hex (blight 1; dm 3, dc 4, dr 4) and Deadly Cover-Up (collect evidence; dc 4, dr 1), against token copies from Sage of the Skies, Q, Three Steps Ahead and Uldaros Theorix.

**Expected:**
- CR 707.10f and 608.3f: a resolved copy of a permanent spell is a token. CR 702.166a: bargain may sacrifice "an artifact, enchantment, or token".
- Blight may put its counter on any creature you control.
- A token copy is a legal bargain sacrifice, and nothing halts.

**Engine:**
- `engine.rs:14463-14468` returns `Err("Bargain token identity is inconsistent")` when `object.v4.is_token != CARD_DEFS[card_def].is_token`. The only exemption is Ob Nixilis via `popular_w04_v1::copy_loyalty`.
- The loop runs over every permanent the caster controls, so any one token copy fails the cast.
- The `Err` becomes `halted = InvalidEffectContinuation` at `engine.rs:25974-25979` (and at the paid path `26550-26557`). `is_castable_now` does not check this, so the cast is offered and then halts.
- Producers of such tokens: `event.rs:10276-10285` (spell copy and Q card copy), `event.rs:7583-7586` (`create_token_copy`, used by Three Steps Ahead at `popular_w06_v1.rs:439`), and w16 `event.rs:10223` (Uldaros).
- The same check exists for collect evidence over the graveyard (`engine.rs:14425-14427`). `legend_rule_v1.rs:145-153` lists tokens to cease by `definition.is_token` only.
- Soak's 0296a33 whitelists `spell_copy_origin`, w14 copies and w16 copies, but still misses `create_token_copy` tokens.

**XMage:** `BargainAbility` filters with `TokenPredicate` only (used by `TorchTheTower.java`).

**Frequency:** common in boros-momo (Sage plus Torch). Rarer through jund's single Q, dimir-control's 2 Three Steps Ahead with 4 Hex, and dimir-reanimator's 2 Uldaros with 4 Hex. Each hit ends the episode with a halt.

**Tests** (`tests/eternal/xcheck_copy_identity_v1.rs`):
- (a) **Sage token, then Torch.** P0 (boros-momo) casts Nurturing Pixie, then Sage of the Skies ({2}{W}); the cast trigger copies it; both resolve. P0 casts Torch the Tower at a P1 creature. Assert `state.engine.halted.is_none()` and a bargain decision is offered with the Sage token as a candidate. Bargain it: the token ceases, the target takes 3 damage, and P0 scries 1.
- (b) **The case soak misses.** P0 controls Emeritus of Ideation. P0 casts Three Steps Ahead with only the {3} copy mode targeting Emeritus, and it resolves. P0 casts Requiting Hex at a P1 creature with MV ≤ 2. Assert no halt, and that blight is offered with Emeritus and its token as candidates.
- (c) **Q copy.** Jund: a Q card copy of Greedy Freebooter resolves into a token, then P0 casts Torch. Assert no halt and the bargain is offered.
- (d) **Uldaros copy (after the w16 merge).** An Uldaros copy token is on P0's battlefield; P0 casts Requiting Hex. Assert no halt.
- Also keep soak's test.

**Likely fix:**
- Treat `object.v4.is_token` as authoritative in `bargain_candidates` (`engine.rs:14463-14468`) and delete the consistency `Err`. The main SBA sweep already does this (`trigger.rs:5512`: `token_defs[..] || obj.v4.is_token`).
- Make the same change at `engine.rs:14425-14427` (evidence) and `legend_rule_v1.rs:145-153` (`|| live.v4.is_token`).
- Drop soak's whitelist.

---

**X03. Sage of the Skies' cast trigger makes no copy if Sage has left the stack.**

Source IDs: IH-03, IH-06, B6-03, C6-M3.

**Expected:**
- CR 113.7a: once triggered, the ability is independent of its source. CR 608.2h: information about its source comes from last known information once the source has left its zone.
- So the trigger copies Sage from LKI, and the copy becomes a token (707.10f). This is the same as Storm and Casualty copies of a countered original.
- The intervening "if you've cast another spell this turn" is checked again on resolution (603.4).
- Sage has no Scryfall ruling; CR 608.2h settles it.

**Engine:**
- `eternal_cube_c4b_v1.rs:1003-1019` `run_sage_copy` calls `engine::copy_spell_for`. That function (`engine.rs:39770-39779`) needs the spell to still be on the stack, so the trigger makes nothing once Sage is gone.
- The design comment at `engine.rs:2851-2856` deliberately says Sage copies "only while it is still on the stack". The same comment says Storm, Casualty and Replicate copy "from a saved spell after it left" (`validate_copy_snapshot`, `EffectOp::CopySpellSnapshot` at `effect.rs:2540`, built at `engine.rs:~43391/43414`).

**XMage:** `CopySourceSpellEffect.java:33-41` uses `getSpellOrLKIStack`.

**Frequency:** common. Sage is a 4-of in both Momo decks. It can be countered with the trigger pending by No More Lies (4c 2, ac 3), Countersculpt (ac 4, dc 4), Three Steps Ahead (dc 2) and We Say Thee Nay! (dm 2), and bounced by Jeskai Revelation (4c 4). Today the engine teaches "counter Sage while its trigger is pending" as a two-for-one.

**Tests:**
- (a) P0 casts Pixie, then Sage; the cast trigger is on top. P1 casts Countersculpt targeting Sage and it resolves (Sage goes to the graveyard). The trigger resolves. Assert P0 controls a 2/3 flying lifelink Sage token (`v4.is_token`) and there is no halt.
- (b) Same, but Jeskai Revelation returns the Sage spell to P0's hand. Assert the token is still created and the Sage card is in P0's hand.
- (c) Sage as the first spell of the turn: no trigger and no copy. Also, if the intervening condition fails at resolution, no copy.
- (d) The existing tests (`tests/eternal/eternal_cube_c4b_v1.rs:1316-1420`, `eternal_sideboard_s1d_v1.rs:2854`) still pass, and the state passes the copy-provenance validators (serialize/replay as in `standard_top10_v1.rs`).

**Likely fix:**
- When the Sage cast trigger is put on the stack, capture a `StackItem` snapshot of the Sage spell, the way Storm does.
- `run_sage_copy` copies the live spell if it is still on the stack, otherwise the snapshot.
- Update `copies_itself_on_the_stack_v1` (`engine.rs:2851-2863`) and `copy_follows_its_parent_v1` (`engine.rs:3245-3258`) so a parent that has left the stack is not rejected as forged provenance. Fix the doc comments at `c4b:1003-1006` and `engine.rs:2851`.

---

**X04. Cavern of Souls' colored mana is dead when floated, and the auto-planner never gives Deceit {B}{B} from Cavern.**

Source IDs: H8-02, C8-M1.

**Expected:**
- CR 106.6 and 605.3a-b: Cavern's "{T}: Add one mana of any color" may be activated with priority. The player chooses the color, and the mana stays in the pool with its restriction.
- It pays for a creature spell of the chosen type, and that spell can't be countered (Cavern ruling 2).
- Deceit rulings 1 and 4: its triggers count all mana spent on the total cost.

**Engine:**
- The manual action is offered (`engine.rs:20112-20123`, because `resolved_source_restriction_v60` is `Some`; `mana.rs:321`) and pushes a `RestrictedManaUnitV1{restriction: CreatureSpellOfChosenTypeV1, source, ..}` (`engine.rs:20693-20735`; struct at `mana.rs:273-278`).
- `spell_floating_pool` (`mana.rs:399-416`) admits a unit only if `restriction_permits` is true. That function returns `false` for this restriction (`mana.rs:1460-1461`, "never floats"), so the mana is lost.
- Inside the planner, Cavern's colors are appended after {C} (`mana.rs:1590-1622`). A `Pip::Hybrid(U,B)` pip tries U first (`mana.rs:1963-1975`, `2003-2015`), and generic pips take {C} (`mana.rs:2178-2181`).
- `e3.rs:2795-2814` `note_spell_payment` marks the spell uncounterable on any Cavern tap. It sees only planner taps, never spent pool units.
- Example: an evoke paid with a floated Swamp {B} plus Cavern records U=1 and B=1, so neither Deceit trigger fires.

**XMage:** `CavernOfSouls.java:44-46` uses `ConditionalAnyColorManaAbility` plus `CavernOfSoulsWatcher`.

**Frequency:** Dimir Reanimator has 2 Cavern and 4 Deceit, and evoking Deceit for its {B}{B} discard is a main line. The dead-mana action is available in every game where Cavern is untapped, so an exploring policy will take it.

**Tests** (`tests/eternal/xcheck_cavern_v1.rs`):
- (a) **Evoke.** P0 controls Cavern (type Elemental) and a Swamp, both untapped, and has Deceit in hand; main 1 with an empty stack. Actions: `ActivateManaAbilityChoice(cavern, B)`, `ActivateManaAbilityChoice(swamp, B)`, `CastSpell(deceit)`, `ChooseCastMode(Alternative)`. Assert the evoke is paid from the pool, the {B}{B} discard trigger goes on the stack, and the spell is in e3's uncounterable list (a Countersculpt on it does not counter).
- (b) **Hard cast.** Cavern {B} floated, plus a Swamp and 4 Islands: both Deceit triggers fire.
- (c) **Restriction.** Floated Cavern mana cannot pay a noncreature spell, a creature of another type, a counter tax or a Ward cost.
- (d) **Regression.** The existing Cavern tests (`cavern_of_souls_names_a_type_...`, `cavern_of_souls_colored_mana_pays_only_...`) still pass.

**Likely fix:**
- In `spell_floating_pool` (`mana.rs:399-416`), admit `CreatureSpellOfChosenTypeV1` units when `e3::cavern_permits(state, unit.source.object, spell_subtypes)` holds (`restriction_permits` has no `state`, so do the check here).
- Where restricted pool units are consumed for a spell (the payment path that ends at `engine.rs:43067`), pass the spent Cavern units into `e3::note_spell_payment` so it marks the spell uncounterable.
- Leave the planner's U-before-B order alone. Floating mana is the player's color control, as it already is for dual lands.

---

**X12. An Enduring return of a Spider-Man copy keeps creature subtypes.**

Source IDs: IH-07 (corrected), H8-06 (corrected), C8-M3. Verification: verifier notes only.

**Expected:** CR 205.3d and Enduring Curiosity ruling 1: a noncreature Enduring return has no creature types.

**Engine:** `eternal_cube_c8b_v1.rs:600-631` builds `effective_subtype_ids` from the copied face's types plus Spider/Human/Hero and ignores `v4.enduring_enchantment_v1`.

**Frequency:** no game action in these decks reads it (Kaito's emblem needs a creature). It affects fidelity and the encoder only.

**Test:** asserted inside TG-03.

**Fix:** in `apply_copied_characteristics`, drop creature subtypes when `live.v4.enduring_enchantment_v1` is set.

### 2.3 Lane R1: resolution effects in `effect.rs` (X05, X07, X09, X10, D5)

**X05. Map explore puts its +1/+1 counter by a raw write, skipping Michelangelo's replacement.**

Source IDs: B7-01, B7-T01 (explore part).

**Expected:** CR 701.44a ("puts a +1/+1 counter on the exploring permanent") with CR 614.1a. Michelangelo, Weirdness to 11 makes it two counters, and a `PlusOneCountersAdded` event is logged.

**Engine:**
- `effect.rs:18907-18913` calls `event::add_plus_one_counters` only when `doubling_season_v48::requires_successor` is true.
- That is never true in December builds: `owns_definition` (`doubling_season_v48.rs:19-28`) is false under `standard-magezero-fixtures`, which `popular-202612-fixtures` turns on (Cargo.toml:42-48).
- So the code does `counters.plus1_plus1.checked_add(1)`. Every other +1/+1 path goes through `event::try_add_plus_one_counters` (`event.rs:3033-3068`), which applies `popular_w12_v1::plus_one_counter_total`.

**XMage:** `ExploreSourceEffect.addCounter` calls `permanent.addCounters`, and Michelangelo's `ModifyCountersAddedEffect` applies, giving 2.

**Frequency:** occasional. Selesnya (4 Michelangelo) receives Maps whenever azorius-control (4 Get Lost) or 4c (1) Get Losts a selesnya permanent other than Michelangelo.

**Test** (`tests/eternal/xcheck_resolution_v1.rs`):
- P0 main 1 with an empty stack. P0 controls Michelangelo, Pawpatch Recruit, a Map Token and one untapped land; the top of P0's library is Llanowar Elves.
- Activate the Map targeting the Recruit, resolve it, and keep the card on top.
- Assert `plus1_plus1 == 2` and a `PlusOneCountersAdded` event for the Recruit in `event_history`.
- Land on top instead: the land goes to hand and the Recruit gets 0 counters.

**Fix:** always route through `event::try_add_plus_one_counters` in `ExploreTarget` and in the `ObjectRef::ThisSource` explore arm. Optionally (D5) fix the same raw-write pattern at `effect.rs:9815` (Undercity) and `25119` (Backup). No card in these decks reaches either.

---

**X10. Explore with an empty library gives no counter.**

Source IDs: B1-01, B7-02, H8-01, C1-M3, C8-M2.

**Expected:** CR 701.44a-b; the Get Lost and Spyglass Siren rulings: "If no card is revealed ... the exploring creature receives a +1/+1 counter." Get Lost ruling R4: no counter if the explorer is no longer on the battlefield.

**Engine:**
- `effect.rs:18888-18891`: `let Some(top) = bind_library_top(..).next() else { continue; };` skips the counter.
- `tests/pauper/affinity_wildfire_value.rs:509-517` (`map_explore_handles_land_nonland_and_empty_libraries`) asserts `plus1_plus1 == 0`, which locks the bug in.

**XMage:** `ExploreSourceEffect.java:114-117` adds the counter when `card == null`.

**Frequency:** very rare. It needs a sorcery-speed Map activation with 0 cards in library.

**Tests:**
- Change line 517 of `affinity_wildfire_value.rs` to expect 1.
- New test: empty library plus Michelangelo gives 2 counters.
- New test: the explorer is sacrificed in response, so no counter and no error.

**Fix:** with no top card, fall through to the counter branch when the explorer is still on the battlefield, via `try_add_plus_one_counters` (same edit as X05).

---

**X07. Seam Rip returning an exiled Aura does not choose a host; the Aura goes to the graveyard.**

Source IDs: C7-M1, B7-T02 (Aura part).

**Expected:**
- CR 303.4f-g and Seam Rip ruling 4: the Aura's owner chooses a legal object to enchant as it returns. The choice is untargeted, so hexproof doesn't matter, but the enchant restriction does.
- Its ETB (Meltstrider's Resolve's fight) then works. With no legal host, it stays in exile.

**Engine:**
- `effect.rs:21051-21116`: host selection (`linked_aura_return_v1::prepare` / `linked_aura_operation_v1::request`) exists only inside `if banishing_light_v1::owns_definition(..)`.
- Seam Rip falls through to a plain `zone_change_preserving_known_identity(record.exiled, Battlefield)` (`effect.rs:21122-21141`).
- The Aura enters unattached, the SBA puts it into the graveyard (`trigger.rs:5135-5146` `invalid_sba_aura`), and the fight finds no host (`popular_w11_v1.rs:669-681`).

**XMage:** `PlayerImpl.moveCards` makes the player choose a host via `AuraReplacementEffect.findEnteringAura`.

**Frequency:** uncommon. Seam Rip is in ac 4, azm 2 and sel 2; Meltstrider's Resolve is in sel 2 and mg 2. Seam Rip usually leaves to the other player's Seam Rip (MV 1), for example in the selesnya mirror.

**Test:**
- P1 controls Llanowar Elves enchanted by Meltstrider's Resolve, plus Pawpatch Recruit, and P0 controls a creature.
- P0's Seam Rip exiles the Resolve. P1 casts its own Seam Rip targeting P0's Seam Rip.
- Assert P1 gets a host choice among Elves and Recruit. The Resolve is attached to the chosen host, which gets +0/+2, and the Resolve's fight trigger goes on the stack targeting up to one P0 creature.
- Variant: P1 controls no creatures, so the Resolve stays in exile.

**Fix:** generalize the Banishing-Light branch to every `battlefield_exile_until_source_leaves` source when the exiled card is an Aura. Keep the token-can't-return check generic.

---

**X09. Kirk's "+1/+0 until end of turn" follows the ObjectId across zone changes.**

Source ID: B6-04.

**Expected:** CR 400.7 and 611.2c. A creature that leaves and re-enters is a new object and is not pumped.

**Engine:**
- `EffectOp::PumpControlled` (`effect.rs:26481-26519`) pushes `ResolvedSetEffect{object_ids}` with no zone-change count.
- It is applied with only `object_ids.contains(&id)` at `engine.rs:35064-35071` (and the haste reads at `35490-35500` and `35852-35861`).
- The engine's own doc at `engine.rs:625-628` names the defect.
- The same producer shape exists at `effect.rs:26525-26555` (`PumpAllUntilEndOfTurn`) and `effect.rs:26900-26930` (`PumpTargetByControlledSubtypeCount`).

**XMage:** `BoostControlledEffect` locks `MageObjectReference`s, which include the zone-change counter.

**Frequency:** rare. It needs Kirk's pump, then Nurturing Pixie returning a creature and a recast in the same turn (boros-momo).

**Test:**
- P0 controls Llanowar Elves (1/1). Kirk enters and P0 chooses +1/+0 (Elves is 2/1).
- Nurturing Pixie returns the Elves and P0 recasts them. Assert effective power 1.
- Also assert Pixie itself is not pumped. The Goblin Bushwhacker and Rally at the Hornburg tests still pass.

**Fix:** in all three producers, push one `ResolvedObjectEffect{object_id, object_zone_change_count, ..}` per affected object (it already checks zone-change count at `engine.rs:35072-35081`; the encoder handles it at `rl.rs:13326`). No `engine.rs` edit is needed.

### 2.4 Lane R2: zone entry and rule effects (X08, X11)

**X08. Escape Tunnel's "can't be blocked this turn" is a layer-6 keyword grant, so ability loss removes it.**

Source IDs: B4-02, C4-M2.

**Expected:** CR 611.2c, 613.1f and the Escape Tunnel ruling: the effect is a rule effect, locked in when the ability resolves. "Loses all abilities" doesn't touch it.

**Engine:**
- `eternal_pauper_pf2a_v1.rs:454-466` runs `GrantKeywordTargetUntilEndOfTurn{CANT_BE_BLOCKED}`, which becomes `ResolvedObjectKeywordEffect` (`effect.rs:26887-26901`).
- That effect is gated by `grant_survives` (`engine.rs:35462-35476`, `continuous_characteristics_v1.rs:330-332`).
- The correct representation already exists: `UntilEndOfTurnEffect::ResolvedObjectCantBeBlockedV1` (`engine.rs:674`), read at `engine.rs:21768` and used by Kaito and Vampire Gourmand.

**XMage:** `EscapeTunnel.java:45` uses `CantBeBlockedTargetEffect`.

**Frequency:** rare. Mono-green runs 2 Escape Tunnel; the Wasp or Tidebinder must hit the same creature before blocks.

**Tests** (`tests/eternal/xcheck_zone_entry_v1.rs`):
- (a) P0 Tunnels Sazh's Chocobo (power ≤ 2) and attacks. In declare attackers, P1 flashes the Wasp targeting the Chocobo. Assert P1 has no legal block on the Chocobo.
- (b) The Tunnel targets Mossborn Hydra with 1 counter. P0 plays a land, and Tidebinder counters the Hydra's own landfall trigger. Assert the Hydra is still unblockable.
- (c) Pair with TG-38(5): the Tunnel target is then doubled to power 4 by Harmonizer and stays unblockable.

**Fix:** in pf2a, push `ResolvedObjectCantBeBlockedV1{object_id, object_zone_change_count, timestamp: next_timestamp, duration: EndOfTurn}` directly, as `vampire_gourmand_v1.rs:174` does. First confirm `vampire_gourmand_v1::cant_be_blocked` (`vampire_gourmand_v1.rs:68`) matches any entry, not only Gourmand's.

---

**X11. A DFC whose front face is a sorcery can be put onto the battlefield by a non-transforming return.**

Source IDs: IH-04, H1-02, B4-03.

**Expected:**
- CR 400.4a and 712.11b ("that card stays in its current zone"; from the stack it goes to the graveyard).
- Esper Origins ruling: "If an effect exiles Summon: Esper Maduin and then instructs you to return it to the battlefield, it remains face up in exile."

**Engine:**
- Exile resets `face_index` to 0 (`state.rs:484`, `531-540`).
- Seam Rip returns cards via `effect.rs:21122-21141` and Starcage via `linked_aura_operation_v1.rs:~2567`. Both propose a plain battlefield zone change.
- The only instant/sorcery guard is `battlefield_back_face_v1` (`event.rs:9992-10006`), which applies only to transformed entry (`plan_transformed_entry_v1`, `event.rs:10010-10027`).
- Maduin has MV 2, so Seam Rip can target it.

**XMage:** `ZonesHandler.java:381-393` refuses the move when `!card.isPermanent(game)`.

**Frequency:** about zero. Mono-green cannot remove an opposing enchantment or artifact, so Seam Rip or Starcage would have to leave through its own controller (for example, azorius-momo's Pixie returning its own Seam Rip). Starcage's {6}{W}{W} ability sends cards to the graveyard instead.

**Test:**
- P1 (mono-green) flashes back Esper Origins, so Maduin is on the battlefield; assert `object_mana_value(maduin) == 2`.
- P0's Seam Rip exiles it, then P0's Nurturing Pixie returns Seam Rip to P0's hand.
- Assert the Esper Origins card stays in exile, there is no halt, and the linked record is consumed.
- Variant: Starcage's sweep, then move Starcage to the graveyard.

**Fix:** a general guard in the `event.rs` ZoneChange commit, next to `plan_transformed_entry_v1`. When `to == Battlefield` and the face that would enter is an instant or sorcery, cancel the move (from the stack, put the card into the graveyard instead). Every return path inherits it. If a caller in `effect.rs` or `linked_aura_operation_v1.rs` mishandles the refused move, hand that off to R1.

### 2.5 Lane P: noncast payment window (X06; design gate first)

**X06. "Counter unless its controller pays" and Ward taxes ignore non-automatic mana sources and open no mana-ability window.**

Source IDs: B1-02, C1-M1.

**Cards:** No More Lies (4c 2, ac 3), We Say Thee Nay! {2}/{4} (dm 2), Theorix Charm mode 1 (dr 2), and Ward {2} on Emeritus (dc, dr). Payers: Treasure (jund via Freebooter, Smaug and Sackville; selesnya via Bejeweled Warg; dimir-midrange via Fountainport), Springleaf Drum (azm 4, bm 2) and Gene Pollinator (jund 4, sel 4).

**Expected:**
- CR 605.3a and 118.3: when a payment is required, the payer may activate any mana ability and chooses the sources.
- Sacrificing a Treasure to pay also triggers The Sackville-Bagginses.

**Engine:**
- `effect.rs:17759` (taxes) and `17609` (Ward) counter immediately when `mana::can_pay` finds no plan.
- `gather_sources` admits only `is_automatic_payment_mana_source()` sources (`card_def.rs:3890-3894`). That excludes Treasure (`build.rs:5130`, `TapAndSacrificeSelf`), Drum (`popular_w13_v1.rs:12-15`) and Pollinator (`build_popular_w12_v1.rs:167`).
- When the player answers "pay", the engine picks the sources (`effect.rs:15216-15220`, `15310-15316` → `engine::pay_plan`).
- Workaround that already works: floated mana counts (`spell_floating_pool`), and the pool survives until the step ends. A player who floats Treasure or Drum mana in response gets the right result, Sackville drains included.

**XMage:** `CounterUnlessPaysEffect.java:100-102` uses the player's normal `ManaCost.pay`.

**Frequency:** uncommon. It needs a tapped-low payer holding non-automatic sources.

**Test:**
- P1 (jund) has 1 untapped land, 2 Treasures and Sackville, and casts a spell. P0 resolves No More Lies on it.
- Expected: P1 is offered the payment and pays {3} with both Treasures plus the land. The spell stays, and Sackville drains twice.
- Variants: Drum plus a summoning-sick creature plus 2 Plains; Gene Pollinator paying Ward {2}.

**Design options:**
- (a) Add a payment sub-decision: when the payer can pay using any mana abilities, offer Pay/Decline. On Pay, enter a window whose legal actions are mana abilities only, then "finish payment". This is 1:1 with the rules and lets the payer choose sources.
- (b) Keep "float before resolution" as the documented model, but count non-automatic sources when deciding whether to prompt.

(a) is needed for 1:1 accuracy. It touches `effect.rs`, `mana.rs`, `engine.rs` and the RL action enumeration, so it runs after T and R1.

### 2.6 Test-only lanes (no `src/` edits)

Each item lists its source IDs. "corr" means the verifier's corrected expectation applies, and that version is the one written here.

**X1: copies** (`tests/eternal/xcheck_copies_v1.rs`)
- **TG-01 (B2-T01). Superior Spider-Man as a copy of Thor.**
  - Setup: P1 (dr) main 1. P0's graveyard has Thor; P1's graveyard has Bitter Triumph and Winternight Stories; P1 holds Superior Spider-Man and Requiting Hex; P1's pool is {2}{U}{B}{B} plus extra.
  - Cast Spider-Man and choose Thor. Assert: named Superior Spider-Man, 4/4 flying legendary, God/Warrior/Spider/Human/Hero.
  - The reflexive trigger exiles the Thor card. Thor's ETB targets are exactly P1's two cards. Choose Triumph: it is castable for the rest of P1's turn, through P0's turn and P1's next turn, and gone after P1's next cleanup.
  - P1 casts Hex (MV 1) at a P0 creature with MV ≤ 2: the Spider-Man deals 1. A creature spell triggers nothing.
- **TG-02 (B5-05, H8-05, B4-07).**
  - (a) Spider-Man copies Emeritus of Ideation and enters prepared, with a castable Ancestral Recall copy in exile; casting it draws 3. The Emeritus card is exiled.
  - (b) Three Steps Ahead's {3} copy of an Emeritus that already spent its prepare: the token is prepared with its own Recall copy, and the original stays unprepared.
  - (c) Spider-Man copies Carnivorous Cultivator and enters prepared with an Enroot copy.
- **TG-03 (IH-07, H8-06; needs X12).** Spider-Man copying Enduring Curiosity dies to Requiting Hex.
  - Assert the Spider-Man card returns, Mind Swap is offered again, and the object is Enchantment-only with no creature subtypes and can't attack.
  - Template: `tests/eternal/eternal_cube_c8c_v1.rs:3010ff` (the Absorbing Man test).
- **TG-04 (C5-M). Spider-Man copies Georgiou.**
  - At life 0, the SBA doesn't make P1 lose. At P1's end step: -3 life, draw 1, 10 Officers.
  - Moving the Spider-Man to the graveyard makes P1 lose at the next SBA.
  - It is an outlaw for Shoot the Sheriff, and it does not share a legend rule with a real Georgiou.
- **TG-05 (B4-07 corr).**
  - Spider-Man copies Mossborn Hydra: a 5/5 trample with landfall doubling.
  - Copies Icetill Explorer: gives an extra land play.
  - Copies Harmonizer or Chocobo: their landfall triggers fire.
- **TG-06 (H3-07 corr). Q copies.**
  - A Q copy of Witherbloom Charm cast in mode 3 destroys a permanent with MV ≤ 2, and the copy ceases.
  - A Q copy of The Ooze while the original is on the battlefield: the legend rule applies, and the loser is not a sacrifice (no Sackville or Biotech trigger, Pursuit's X unchanged).
  - A Q copy of Obsessive Pursuit enters as a token. Witherbloom mode 1 sacrifices it: Sackville drains 1 and Pursuit's X counts it.
- **TG-07 (B5-10 corr; after the w16 merge).** Uldaros exiles Deadly Cover-Up (5) and Requiting Hex (1), total 6.
  - The Hex copy is offered blight 1 and gains 2.
  - The Cover-Up copy is offered collect evidence 6 when the graveyard's MV is at least 6.
  - Bitter Triumph plus Cover-Up (7) can't both be cast.

**X2: ability loss** (`tests/eternal/xcheck_ability_loss_v1.rs`)
- **TG-08 (B2-T02). Tidebinder counters ETB triggers.**
  - Tablet of Discovery's ETB: nothing is milled, and both of Tablet's mana abilities fail (manual and auto-pay) until Tidebinder dies.
  - Thor's ETB: Thor loses flying and its cast trigger.
  - Pit of Offerings' ETB: nothing is exiled, and Pit still taps for {C}, because a land isn't affected.
- **TG-09 (H8-07).**
  - (a) Tidebinder counters Deceit's evoke sacrifice: Deceit stays as a 5/5 with no abilities.
  - (b) Tidebinder counters Enduring Curiosity's return trigger: the card stays in the graveyard, with no suppression afterwards.
  - (c) Tidebinder counters Spider-Man's reflexive exile: the card stays in the graveyard, and the Spider-Man stays a copy with no abilities.
- **TG-10 (B5-04).**
  - Georgiou's controller at -1 life; P1's Wasp stings Georgiou. Assert P0 loses at the SBA.
  - Tidebinder counters Georgiou's end-step trigger at life 2: no life loss, draw or Officers, and Georgiou loses its abilities.
- **TG-11 (B5-06 corr).**
  - The Wasp targets a prepared Emeritus and P1 pays ward {2}: Emeritus is tapped, loses flying and ward, stays prepared, and the Recall copy is still castable.
  - An already-prepared Emeritus attacks with 9 cards in the graveyard and exiles 8: still exactly one Recall copy.
- **TG-12 (H1-03 corr, B4-06 corr, H2-M2).**
  - (a) The Wasp stings an earthbent land creature, which is then Bolted: it returns tapped.
  - (b) A prepared Cultivator stung by the Wasp stays prepared.
  - (c) Tidebinder counters Kaito's 0 ability on Kaito's turn. On later turns he is a 3/4 Ninja creature only: no hexproof and no loyalty activations.
  - (d) Tidebinder counters Maduin's chapter II. No lore counter at precombat main and no sacrifice while Tidebinder remains (CR 715.2d, 715.3c, 704.5s). If Maduin would die, the finality counter exiles it. Lore counters resume after Tidebinder leaves.
- **TG-13 (B6-07).** The Wasp stings first, then Practiced Offense grants double strike: the creature has double strike. Reverse the order: it doesn't (CR 613.7).
- **TG-14 (B4-08 parts 3-4).** A crewed Lumbering Worldwagon stung by the Wasp is 0/4. A Meltstrider's Resolve host that loses its abilities keeps +0/+2 and "can't be blocked by more than one creature".

**X3: stack and counters** (`tests/eternal/xcheck_stack_v1.rs`)
- **TG-15 (B1-03, B1-04, B1-05 corr). Granted flashback.**
  - The Flashback card on Consult the Star Charts, then cast it kicked from the graveyard: 2 cards to hand, and Consult ends in exile.
  - A Day of Judgment cast with granted flashback and then countered by No More Lies goes to exile; bounced by Jeskai Revelation, it also goes to exile.
  - Flashback cast on P1's turn: the sorcery is not castable on P1's turn or on P0's next turn, because the grant expired.
- **TG-16 (B1-06 corr). Jeskai Revelation.** It returns Inevitable Defeat to P1's hand. A returned spell copy ceases. With two creature targets both removed, nothing happens: no Monks, draw or life.
- **TG-17 (B1-07).** Inevitable Defeat whose target was removed: both life totals unchanged.
- **TG-18 (B1-08).** Inevitable Defeat at Emeritus with ward unpaid: the spell stays and resolves.
- **TG-19 (B1-10).** Mistrise Village, then a spell cast from Cori's exile; No More Lies unpaid: the spell stays.
- **TG-20 (B2-T03 corr, H3-06 corr). Spell Snare legality.**
  - Legal targets: kicked Consult, Guiding Hydra with X=1, Wan Shi Tong with X=0, Lively Dirge with both modes (+{1}/+{2}), We Say Thee Nay! with teamwork, and Esper Origins cast with flashback (countered, it goes to exile).
  - Not legal: Hydra with X=2, Wan Shi Tong with X=1.
- **TG-21 (B2-T06 corr).** Tablet plus an Island against No More Lies' {3}: no pay prompt, and the spell is exiled. A floated restricted {R} (after casting the Flashback card) plus 2 lands still can't pay. Ward {2} can't use the restricted mana.
- **TG-22 (B7-T03 corr, C7-M2).** Countersculpt on Surrak: Surrak resolves, P0 empowers Jace to loyalty 1, and P1 draws nothing. Countersculpt whose target has left fizzles with no empower.
- **TG-23 (B5-07 corr). Three Steps Ahead partial illegality.**
  - Copy + loot whose copy target (Georgiou, Emeritus or an Illusion token) is removed: the spell fizzles with no loot.
  - Counter + copy with the creature removed: the spell is countered and no token is made.
  - Counter + loot with the spell gone: fizzle.
- **TG-24 (B5-01, B5-02). Nowhere to Run.**
  - On P1's turn, Bolt targets Kaito; NTR leaves the battlefield in response: Bolt fizzles. NTR's own ETB fizzles the same way.
  - NTR plus Bolt at Emeritus: no ward trigger, and NTR leaving afterwards still triggers no ward.
  - NTR lets Bitter Triumph target Kaito on P1's turn.
- **TG-25 (B2-T05). Thor.** A Spell Snare exiled by Thor is cast on P1's turn: Thor deals 1. Kicked Consult: 2. The Flashback card: 1. Sear cast with flashback: 2, and Sear ends in exile.
- **TG-26 (H8-04).** Kaito's ninjutsu in the first-strike damage step: Kaito deals 3 in the regular wave, and Enduring Curiosity draws.

**X4: lands and life** (`tests/eternal/xcheck_lands_life_v1.rs`)
- **TG-27 (B1-09).** Cori activated in P1's end step: the card is playable through P0's whole next turn and gone after P0's cleanup.
- **TG-28 (B1-11).** Great Hall played and animated the same turn: neither {T} mana ability is offered, and it can't attack.
- **TG-29 (B1-13 corr, C2-M2, B7-T04 corr, B5-15). Land-type enablers.**
  - Multiversal Passage choosing Island: Cori enters untapped, and Riverpyre Verge and Floodfarm Verge offer {U}.
  - Passage choosing Mountain: Mistrise Village enters untapped, Cori enters tapped.
  - Hallowed Fountain lets Cori enter untapped. Temple Garden turns on Hushwood Verge's {W}. Theorist's Sanctum (an Island) turns on Floodfarm's {U}. Watery Grave turns on Gloomlake Verge's {B}.
  - Passage choosing Swamp does not turn on Hushwood.
- **TG-30 (B2-T09 corr).** Starting Town on the draw: untapped in P1's round 3, tapped in round 4.
- **TG-31 (B5-08).** Restless Reef animates (4/4 Shark with deathtouch) and attacks, milling P0's own library by 4. A Reef played this turn can't attack or tap for mana.
- **TG-32 (B7-T05 corr).** Petrified Hamlet naming Restless Anchorage: no {1}{W}{U} activation for any Anchorage, including Hamlet's controller's own, but it still taps for W, U or C. An Anchorage already animated stays a Bird until end of turn. Naming Theorist's Sanctum blocks its empower ability.
- **TG-33 (H8-08).** Fountainport's abilities. Damage to Kaito while he is a creature doesn't remove loyalty. An opponent paying shockland life counts as losing life for Kaito's 0.
- **TG-34 (B5-03 corr, B5-14).**
  - Georgiou's controller at -2: Watery Grave enters tapped with no choice; Great Hall's pay-1-life ability can't be activated but {C} can; Bitter Triumph offers only the discard branch and is uncastable when it is the only card in hand (path `spell_costs_v1.rs:666-672` → `mana.rs:876-877`).
  - Bitter Triumph at life 2 with no other card: uncastable. At life 3: castable, and the caster loses at the SBA.
  - Kaito as a planeswalker can be targeted.

**X5: landfall, counters and sacrifice** (`tests/eternal/xcheck_landfall_counters_v1.rs`)
- **TG-35 (B4-04 corr).** Ba Sing Se plus Fabled Passage plus one other land. Earthbend the Passage, then crack it.
  - The return resolves first (landfall 1). The fetch then sees 4 lands and untaps the basic (landfall 2).
  - Chocobo gets 2 counters.
- **TG-36 (B4-05 corr). Earthbent lands against mass removal.**
  - Day of Judgment hits 2 earthbent lands plus Sapling Nursery: both lands return tapped, Nursery makes 2 tokens, and Ascension gets 2 quest counters.
  - Starcage exiles earthbent lands: they return at once.
  - Strategic Betrayal, where mono-green chooses an earthbent land: it returns.
  - A land earthbent twice and then Bolted returns once.
- **TG-37 (B1-14 corr).** Avengers Disassembled mode 2 against a landfall board: the opponent searches, the basic enters tapped, landfall triggers, and the library is shuffled. Declining the search means no shuffle.
- **TG-38 (B4-08 parts 1, 2 and 5).**
  - Two Icetill Explorers: 3 land plays, including from the graveyard.
  - The controller orders simultaneous landfall triggers.
  - Harmonizer's doubling is locked in at resolution.
  - An Escape Tunnel target doubled to power 4 is still unblockable.
- **TG-39 (B7-T01 corr). Michelangelo's +1 on every counter source.**
  - Ouroboroid's power N is read once, and each creature gets N+1.
  - Pawpatch Recruit's counter, Bejeweled Warg's Wolf counter and Abandoned Air Temple each give 2.
  - Map explore gives 2 (after X05).
- **TG-40 (H3-09 corr, C3-M2).** Break Under Pressure forces jund to sacrifice a Q token copy or a Gene Pollinator: Sackville, Biotech and Pursuit all count it. Torch bargaining a Treasure, Clue or Lander: Sackville drains 1, Biotech deals 2, and Pursuit's X counts it.
- **TG-41 (H3-05, B5-12).** Wan Shi Tong cast with X=4 is still a legal target for Witherbloom mode 3 and Requiting Hex (battlefield MV 2).
- **TG-42 (H3-08 corr).** A Lander activation and Lively Dirge's search each make Wan Shi Tong trigger after they finish resolving, even when nothing is found.
- **TG-43 (B5-11, PLAUSIBLE).**
  - Deadly Cover-Up with evidence exiles the Enduring Curiosity that just died from the opponent's graveyard: its return trigger does nothing.
  - Choosing a basic land card exiles every card with that name from the opponent's graveyard, hand and library, and they draw for each one from hand.

**X6: single-card branches** (`tests/eternal/xcheck_misc_v1.rs`)
- **TG-44 (B2-T08).** Strategic Betrayal: Kaito on the caster's turn and an impending Overlord are not candidates; an animated Great Hall and a Monk token are.
- **TG-45 (B2-T07).** Pit of Offerings holding Deceit and Inevitable Defeat offers exactly W, U, B, R (never C from the colored ability). Take Defeat out of exile and it offers U and B.
- **TG-46 (B2-T04).** Stock Up: pick 2, order the rest on the bottom, opponent sees nothing. A 1-card library needs no prompt; an empty library causes no loss.
- **TG-47 (B6-05 corr).** Momo on the battlefield, Nurturing Pixie cast first: Sage of the Skies then costs the full {2}{W}.
- **TG-48 (B6-06 corr).** Quantum Riddler with at most 1 card in hand: Steamcore Scholar draws 3, then the discard choice.
- **TG-49 (B7-T02 corr).** Seam Rip on a Jace token or a Map: the token ceases and never returns. Seam Rip leaving before its ETB resolves: nothing is exiled (CR 610.3b, ruling 5).
- **TG-50 (B7-T06 corr). Starcage.**
  - Guiding Hydra returns with X=0 and dies as a 1/0. Wan Shi Tong returns with no counters.
  - Azorius-control's own animated Anchorage and Maps are exiled; the Maps cease, and the Anchorage returns as a tapped non-creature land.
- **TG-51 (B7-T07 corr).** The Theorist used +1 at sorcery speed, then Jace's Machinations: no -2 that turn. On P1's turn, after a fresh Machinations, the -2 can be activated at instant speed.
- **TG-52 (B7-T08 corr).** Brightglass Gearhulk finds Seam Rip and Guiding Hydra (MV 1), reveals both and shuffles.

### 2.7 Deferred model deviations (do not block training)

| ID | Source | What | Why deferred | Fix site |
|---|---|---|---|---|
| D1 | H3-03 | Sackville's "another" is compared by ObjectId only (`popular_w14_v1.rs:296-306`, `1265`) | Zero frequency: nothing in these decks blinks Sackville with its trigger pending | after lane/encfill merges |
| D2 | H3-02 | Shockland and Passage "pay 2 or enters tapped" is chosen after the land is on the battlefield; declining taps it (`e3.rs:2667-2726`) | No card in the 141 reads "becomes tapped" or an entering land's tapped state | e3.rs |
| D3 | B5-13 | Bitter Triumph's pay-3-life branch is an alternative cost suppressed by name (`eternal_legacy_e8a_v1.rs:2646-2673`; `build_eternal_e8a_v1.rs:407`) | Reachable only through Uldaros, which lane/w16 is fixing | e8a; model it like Feed the Cycle's `additional_cost_choices` |
| D4 | C2-M1 | We Say Thee Nay!'s teamwork is an `AltCostDef` (`build_popular_w07_v1.rs:61`); CR 702.194a makes it an additional cost | No observable difference in these decks | w07 |
| D5 | B7-01 corr | Raw +1/+1 writes at `effect.rs:9815` and `25119` | Unreachable here | optional in R1 |
| D6 | H8-03 (refuted) | The legacy combat path (no 510.1c division choice, no first-strike priority) is still selectable by HarnessV2, non-London and schema 1-2 sessions | No configured Standard runner reaches it | add a guard that refuses Standard decks without Foundations combat |

---

## 3. Coverage table

Paths: `te/` = `mtg-kernel/tests/eternal/`, `ts/` = `mtg-kernel/tests/standard/`, `tp/` = `mtg-kernel/tests/pauper/`.

Decks: 4c, azm (azorius-momo), jund, sel (selesnya-aggro), mg (mono-green-landfall), dm (dimir-midrange), ac (azorius-control), dc (dimir-control), dr (dimir-reanimator), bm (boros-momo).

XMage values:
- "yes": the class was read and compared.
- "partial": the class exists and was compared against oracle text, not read line by line.
- "no": XMage lacks the card.

All 141 cards were reviewed, and every ruling was checked (374/374).

| Card | Decks | Rulings | Clauses checked | Existing tests | XMage | Open |
|---|---|---|---|---|---|---|
| Abandoned Air Temple | sel 2, bm 1 | 1/1 | tapped unless basic; W; {3}{W},T counters each | te/eternal_cube_c2b_v1.rs:1085,1115 | yes | TG-39 |
| Avengers Disassembled | 4c 1 | 0/0 | modes; partial/whole fizzle; 3 to each; destroy land → may search tapped basic → shuffle | te/popular_w04_v1.rs:540,595 | yes | TG-37 |
| Ba Sing Se | mg 3 | 7/7 | tapped unless basic; G; earthbend 2 (sorcery); return under earthbender (701.66) | te/popular_w11_v1.rs suite | yes (XMage returns under owner: XMage bug) | TG-12/35/36 |
| Bejeweled Warg | sel 4 | 0/0 | modal ETB: Wolf counter or Treasure | te/popular_w12_v1.rs (5) | yes | TG-39 |
| Biotech Specialist | jund 4 | 0/0 | ETB Lander; artifact-sac trigger, LKI; Lander recipe | te/popular_w14_v1.rs (~8) | yes | TG-40 |
| Bitter Triumph | dm 2, dc 1, dr 3 | 0/0 | discard-or-3-life; creature/PW target | te/eternal_legacy_e8a_v1.rs:726; te/eternal_pauper_pf1c_v1.rs:885 | yes | D3, TG-34 |
| Blazemire Verge | jund 2 | 0/0 | B; R if Swamp/Mountain | te/eternal_cube_c2a_v1.rs VERGES | yes | — |
| Blood Crypt | jund 4 | 6/6 | types; pay 2 or tapped; life ≥ 2 | te/eternal_cube_c2a_v1.rs:697-1060 | yes | D2 |
| Blooming Marsh | jund 4 | 2/2 | fastland | ts/standard_lands_v1.rs | yes | — |
| Break Under Pressure | dc 1 | 3/3 | greatest-MV group sacrifice; gain 2 | te/popular_w15_v1.rs:242-319 | yes | TG-40 |
| Brightglass Gearhulk | sel 2 | 0/0 | optional search ≤ 2 MV ≤ 1 | ts/standard_family_g_v1.rs:3331 | yes | TG-52 |
| Captain James T. Kirk | bm 3 | 1/1 | ETB/attack modes; empty hand → any; Officer; team +1/+0 | te/popular_w01_v1.rs:289,313,342 | yes | X09 |
| Captain Marvel, Earth's Protector | ac 1 | 0/0 | statics; power-up per incarnation; counters | te/popular_w08_v1.rs | yes | — |
| Carnivorous Cultivator // Enroot | mg 3 | 15/15 | enters prepared; Enroot; land return; CR 723 | te/eternal_vintage_e7b_v1.rs:1328,1381,1398 | yes | TG-05/12 |
| Cavern of Souls | mg 1, dr 2 | 4/4 | type choice; restriction; uncounterable; planner color | 2 cavern tests | yes | X04 |
| Consult the Star Charts | 4c 3, ac 4, dc 4 | 5/5 | X = lands; kicker pick 2; bottom random | te/popular_w06_v1.rs:237 | yes | TG-15/20/25 |
| Cori Mountain Monastery | 4c 1 | 2/2 | tapped unless Plains/Island; impulse until end of next turn | te/popular_w05_v1.rs:215,241 | yes | TG-27/29 |
| Countersculpt | ac 4, dc 4 | 4/4 | {1} or behold Jace; counter; empower 1 | te/popular_w06_v1.rs:620-691 | partial | TG-22 |
| Day of Judgment | 4c 2, ac 3 | 0/0 | destroy all in one batch | te/popular_w06_v1.rs:168 | yes | TG-36 |
| Daydream | azm 4 | 7/7 | exile/return with counter; tokens and copies don't return; flashback | te/popular_w13_v1.rs:642,951,2303 | yes | — |
| Deadly Cover-Up | dc 4, dr 1 | 3/3 | evidence 6; wrath; same-name exile; draws | te/popular_w07_v1.rs:1158; tp/pauper_optional_costs.rs:419 | yes | TG-07/43 |
| Deceit (w16) | dr 4 | 5/5 | UU bounce; BB discard; evoke; whole-cost count | te/popular_w16_v1.rs (14) | yes | X04, TG-09 (+ known Spider-Man fix on w16b) |
| Demolition Field | mg 1 | 2/2 | C; destroy opposing nonbasic; opponent searches first | te/popular_w11_v1.rs | yes | — |
| Deserted Beach | ac 4 | 1/1 | slowland | ts/standard_lands_v1.rs | partial | — |
| Dream Beavers | dm 4 | 0/0 | flying; drain 1; scry 1 | dream_beavers test | yes | — |
| Duress | dr 3 | 0/0 | noncreature nonland discard | duress tests | yes | — |
| Earthbender Ascension | mg 4 | 7/7 | ETB earthbend then basic; quest; reflexive at 4+ | te/popular_w11_v1.rs | yes | TG-35/36 |
| Elven Passage | mg 2 | 3/3 | sac fetch; behold Elf untap | te/popular_w11_v1.rs | yes | TG-35 |
| Emeritus of Ideation // Ancestral Recall | dc 1, dr 1 | 15/15 | flying; ward 2; prepared; exile 8 re-prepare | te/eternal_cube_c8a_v1.rs:1886,1923; step_bound:1014 | yes | TG-02/11 |
| Enduring Curiosity | dm 4 | 3/3 | flash; combat draw; enchantment return | ts/standard_family_d_v1.rs; te/eternal_cube_c8c_v1.rs:3010ff | yes | X12, TG-03/09/43 |
| Erode | azm 1, bm 1 | 1/1 | destroy; controller may fetch tapped basic | te/eternal_legacy_e8a_v1.rs ~780,811 | yes | — |
| Escape Tunnel | mg 2 | 4/4 | fetch; locked unblockability | te/eternal_pauper_pf2a_v1.rs:422 | yes | X08, TG-38 |
| Esper Origins // Summon: Esper Maduin | mg 3 | 20/20 | surveil/gain; transform return with finality; flashback; chapters; back-face MV 2 | te/popular_w11_v1.rs:2064-2510 | yes | X11, TG-12 |
| Fabled Passage | mg 4 | 2/2 | fetch tapped; untap at ≥ 4 lands | te/eternal_cube_c2b_v1.rs:1007,1055 | yes | TG-35 |
| Feed the Cycle | dc 1 | 5/5 | forage or {B}; destroy | te/popular_w15_v1.rs | yes | — |
| Flashback | 4c 2 | 10/10 | EOT grant; cost; 702.34a exile; timing; kicker | te/eternal_cube_c1c_v1.rs:2109-2177; c1b:1690-1760 | yes | TG-15 |
| Floodfarm Verge | azm 4, ac 4 | 0/0 | W; U if Plains/Island | ts/standard_lands_v1.rs:30-37 | partial | TG-29 |
| Floodpits Drowner | dm 3 | 1/1 | tap+stun; shuffle ability | 2 tests | yes | — |
| Fountainport | dm 1 | 0/0 | four abilities | catalog only | yes | TG-33, X06 |
| Gene Pollinator | jund 4, sel 4 | 1/1 | tap another permanent (sick OK) | te/popular_w12_v1.rs ~795,868 | yes | X06 |
| Georgiou, Terran Emperor | dc 1 | 3/3 | end-step drain/draw/Officers; 704.5a waiver | te/popular_w15_v1.rs:1287-1420 | yes | TG-04/10/34 |
| Get Lost | 4c 1, ac 4 | 7/7 | destroy; Maps to its controller; explore | tp/affinity_wildfire_value.rs:460-519 (wrong assert); ts/standard_magezero_catalog_v1.rs:1204 | yes | X05, X10 |
| Gleaming Bastion | azm 4 | 0/0 | ETB/mana | te/popular_w13_v1.rs | yes | — |
| Gloomlake Verge | dm 4, dc 4, dr 4 | 0/0 | U; B if Island/Swamp | ts/standard_lands_v1.rs:391 | yes | TG-29 (P3) |
| Great Hall of the Biblioplex | 4c 4, dc 1 | 1/1 | C; pay-1-life restricted colors; animate; Wizard trigger | te/popular_w05_v1.rs:306,363 | yes | TG-28/34 |
| Greedy Freebooter | jund 4 | 0/0 | dies: scry + Treasure | w14 tests | yes | X01 (Q copy) |
| Guiding Hydra | azm 1, sel 1, bm 1 | 0/0 | X counters; combat trigger | te/popular_w12_v1.rs:484-747 | yes | TG-20/50 |
| Hallowed Fountain | 4c 2, azm 4, ac 4 | 6/6 | shockland; forced-tapped stays tapped | te/eternal_cube_c2a_v1.rs:760-782,1035-1048 | yes | D2 |
| Harvester of Misery | dr 1 | 1/1 | menace; ETB -2/-2 locked set; hand ability | te/eternal_cube_c3a_v1.rs (3) | yes | — |
| Hushwood Verge | sel 4 | 0/0 | G; W if Forest/Plains | ts/standard_lands_v1.rs | partial | TG-29 |
| Icetill Explorer | mg 4 | 3/3 | extra land; graveyard lands; landfall mill | te/eternal_legacy_e7a_v1.rs:840 | yes | TG-05/38 |
| Inevitable Defeat | 4c 3 | 1/1 | uncounterable; exile; its controller loses 3; gain 3 | te/popular_w06_v1.rs:211 | yes | TG-17/18 |
| Inspiring Vantage | bm 3 | 2/2 | fastland | ts/standard_lands_v1.rs:252 | yes | — |
| Jace's Machinations | ac 3, dc 2 | 5/5 | instant-speed loyalty; empower | te/popular_w06_v1.rs:567-610 | partial | TG-51 |
| Jeskai Revelation | 4c 4 | 2/2 | bounce spell or permanent; 4 dmg; Monks; draw; life; fizzle | te/popular_w06_v1.rs:347,383 | yes | TG-16 |
| Kaito, Bane of Nightmares | dm 4 | 10/10 | ninjutsu; creature on own turn; hexproof; emblem; 0/-2 | ts/standard_magezero_family_ef_v1.rs:17-171; te/standard_staged_draws_v1.rs:198-235 | yes | TG-12/24/26/33 |
| Lively Dirge | jund 4 | 14/14 | spree search/return ≤ 4 MV; MV 2 | te/popular_w14_v1.rs (9) | yes | TG-20/42 |
| Llanowar Elves | sel 4, mg 4 | 0/0 | {T}: G; summoning sickness | many | skimmed | — |
| Lumbering Worldwagon | mg 1 | 0/0 | power CDA; search; crew 4 | 4 tests | yes | TG-14 |
| Meltstrider's Resolve | sel 2, mg 2 | 0/0 | Aura; fight; +0/+2; one blocker max | te/popular_w11_v1.rs | yes | X07, TG-14 |
| Meticulous Archive | ac 2 | 0/0 | Plains Island; surveil | e4b listing | partial | TG-29 |
| Michelangelo, Weirdness to 11 | sel 4 | 5/5 | Mutagen; +1 replacement | te/popular_w12_v1.rs (7; 1013-1044) | yes | X05, TG-39 |
| Mightform Harmonizer | mg 4 | 2/2 | landfall doubling; warp | te/popular_w11_v1.rs:528,584 | yes | X02, TG-38 |
| Mistrise Village | 4c 1 | 1/1 | tapped unless Mountain/Forest; uncounterable next spell | te/popular_w05_v1.rs:284 | yes | TG-19/29 |
| Momo, Friendly Flier | azm 4, bm 4 | 1/1 | first non-Lemur flier discount | te/popular_w13_v1.rs:1203-1374 | yes | TG-47 |
| Mossborn Hydra | mg 3 | 5/5 | trample; entry counter; landfall doubling | w11 tests | yes | TG-05/38 |
| Multiversal Passage | 4c 1, azm 2, sel 2, dm 3, ac 1, bm 2 | 0/0 | type choice; pay 2 or tapped | te/eternal_cube_c2a_v1.rs:1324-1420 | yes | TG-29, D2 |
| Ni'Var Science Academy | dc 2 | 1/1 | slowland; modes | te/popular_w15_v1.rs (6) | yes | — |
| No More Lies | 4c 2, ac 3 | 0/0 | counter unless {3}; exile; payment | te/eternal_cube_c1c_v1.rs:1240-1340 | yes | X06 |
| Nova Hellkite | bm 4 | 0/0 | flying haste; ETB ping; warp | te/popular_w01_v1.rs:703 | yes | X02 |
| Nowhere to Run | dc 1 | 3/3 | flash; -3/-3; hexproof bypass; ward suppression | te/popular_w15_v1.rs:1135-1270 | yes | TG-24 |
| Nurturing Pixie | azm 1, bm 4 | 0/0 | return own permanent; counter | te/popular_w13_v1.rs:1419-1528 | yes | — |
| Obsessive Pursuit | jund 4 | 2/2 | lose 1 + Clue; attack X counters | w14 (6) | yes | TG-06/40 |
| Ouroboroid | sel 4 | 2/2 | power read once; counters on each | te/eternal_cube_c4b_v1.rs ~2000-2040 | yes | TG-39 |
| Overlord of the Balemurk | dr 2 | 5/5 | impending; mill 4 return | e8a + family_d tests | yes | — |
| Pawpatch Recruit | sel 4 | 11/11 | offspring; targeted → counter | ts/standard_family_d_v1.rs:1398-1466 | yes | TG-39 |
| Petrified Hamlet | ac 3, dc 3 | 3/3 | name; ban non-mana abilities; grant {C} | te/eternal_legacy_e5b_v1.rs:760; te/eternal_moon_payment_v1.rs:1056-1207 | partial | TG-32 |
| Pinnacle Starcage | ac 2 | 6/6 | MV ≤ 2 exile until leaves; recycle | te/popular_w08_v1.rs:345-428 | partial | X11, TG-36/50 |
| Pit of Offerings | 4c 2 | 2/2 | up to 3 graveyard cards; linked colors; {C} | te/popular_w15_v1.rs:485-694 | yes | TG-08/45 |
| Practiced Offense | azm 4, sel 4, bm 2 | 6/6 | counters; DS/lifelink; flashback | te/popular_w12_v1.rs | yes | TG-13 |
| Q, Stacking the Deck | jund 1 | 4/4 | grant; copy cast; token; ceases | te/popular_w14_v1.rs:1999-2303 (13) | no | X01, TG-06 |
| Quantum Riddler | azm 4 | 3/3 | ETB draw; draw replacement; warp | te/eternal_legacy_e5b_v1.rs:1205-2934 | yes | X02, TG-48 |
| Requiting Hex | dm 3, dc 4, dr 4 | 8/8 | blight; MV ≤ 2; gain if blighted | te/popular_w02_v1.rs:501,622 | yes | X01, TG-07/41 |
| Restless Anchorage | ac 1 | 3/3 | Bird animation; attack Map | te/popular_w05_v1.rs:524 | partial | TG-32/50 |
| Restless Reef | dm 2, dc 1, dr 4 | 2/2 | Shark animation; attack mill 4 any player | catalog only | yes | TG-31 |
| Riverpyre Verge | 4c 1 | 0/0 | R; U if Island/Mountain | ts/standard_lands_v1.rs | yes | TG-29 |
| Sacred Foundry | 4c 3, bm 4 | 4/4 | shockland | c2a | yes | D2 |
| Sage of the Skies | azm 4, bm 4 | 0/0 | cast copy, intervening if; token | te/eternal_cube_c4b_v1.rs:1316-1420; te/eternal_sideboard_s1d_v1.rs:2854 | yes | X01, X03 |
| Salt Vampire | dm 3 | 0/0 | look/exile; opponent draws | 2 tests | yes | — |
| Sapling Nursery | mg 2 | 3/3 | affinity; landfall token; indestructible grant | w11 tests | yes | TG-36 |
| Sazh's Chocobo | mg 4 | 3/3 | landfall counter | te/popular_w11_v1.rs | yes | TG-05/38 |
| Seam Rip | azm 2, sel 2, ac 4 | 5/5 | exile opponent's MV ≤ 2 until leaves | ts/standard_magezero_family_ef_v1.rs:1152 | partial | X07, X11, TG-49 |
| Sear | 4c 3 | 0/0 | 4 to creature/PW | te/eternal_cube_c1c_v1.rs:881-930 | yes | — |
| Seasoned Cryomancer | dr 3 | 0/0 | loot 2; tap/stun per nonland; graveyard ability | te/eternal_cube_c6b_v1.rs (5) | no | — |
| Shattered Sanctum | 4c 3 | 0/0 | slowland | te/popular_w05_v1.rs:98-125 | yes | — |
| Shipwreck Marsh | dm 1, dc 4, dr 4 | 1/1 | slowland | te/popular_w05_v1.rs:120 | yes | — |
| Shoot the Sheriff | dm 2, dc 1 | 4/4 | non-outlaw filter | ts/standard_magezero_catalog_v1.rs:1103 | yes | — (B5-09 refuted) |
| Smaug the Magnificent | jund 1 | 0/0 | Treasure-count damage; upkeep Treasure | 4 tests | yes | — |
| Soulstone Sanctuary | dm 2 | 2/2 | {4}: 3/3 with all creature types | 2 tests | yes | — |
| Spell Snare | 4c 2, dm 1, ac 2, dc 3 | 0/0 | stack MV == 2 incl. X | te/eternal_sideboard_s1c_v1.rs:390 | yes | TG-20 |
| Springleaf Drum | azm 4, bm 2 | 2/2 | tap another creature (sick OK) | te/popular_w13_v1.rs:413,1255 | yes | X06 |
| Spyglass Siren | dm 4 | 7/7 | ETB Map; explore | siren_and_reinforcements test | yes | X10 |
| Starfield Shepherd | azm 4, bm 4 | 1/1 | search Plains or MV ≤ 1; warp | te/popular_w13_v1.rs:1570-1642,2303 | yes | X02 |
| Starting Town | 4c 2, jund 4, sel 3, bm 2 | 1/1 | own turns 1-3 untapped; C; pay 1 any color | ts/standard_lands_v1.rs:294-349 | yes | TG-30 |
| Steam Vents | 4c 1 | 6/6 | shockland | c2a | yes | D2 |
| Steamcore Scholar | azm 4 | 1/1 | draw 2; conditional discard | te/popular_w13_v1.rs:1768-1891 | yes | TG-48 |
| Stock Up | 4c 4 | 0/0 | look 5, pick 2, bottom ordered | catalog only | yes | TG-46 |
| Stomping Ground | jund 4 | 4/4 | shockland | c2a | yes | D2 |
| Stormcarved Coast | 4c 2 | 0/0 | slowland | te/popular_w05_v1.rs | yes | — |
| Strategic Betrayal | 4c 1, dr 1 | 1/1 | opponent chooses creature; exile with graveyard | te/popular_w07_v1.rs:1013 | yes | TG-44 |
| Sunbillow Verge | bm 4 | 0/0 | conditional colors | te/popular_w05_v1.rs ~132 | yes | — |
| Superior Spider-Man | dr 4 | 2/2 | Mind Swap; name/4/4/subtypes; reflexive exile; deferred triggers | te/eternal_cube_c8b_v1.rs:694-900 | yes | X12, TG-01..05 (+ known Deceit fix) |
| Surrak, Elusive Hunter | sel 2 | 0/0 | uncounterable; targeted draw | ts/standard_family_g_v1.rs:1838 | yes | TG-22 |
| Tablet of Discovery | 4c 4 | 1/1 | mill + play; R; restricted RR | te/popular_w07_v1.rs:313-905 | yes | TG-08/21 |
| Temple Garden | sel 4 | 6/6 | shockland | c2a | partial | D2, TG-29 |
| The Naked Time | bm 4 | 0/0 | chapters; II delayed trigger | te/popular_w13_v1.rs:1964-2134 | yes | — |
| The Ooze | jund 1 | 3/3 | counter-creature leaves trigger; Mutagen | te/popular_w12_v1.rs:1104-1368 | yes | TG-06 |
| The Sackville-Bagginses | jund 4 | 0/0 | ETB sacrifice another; token-sac drain | w14 (5) | yes | D1, TG-40 |
| The Theorist, Jace Beleren | ac 4, dc 4, dr 2 | 1/1 | +1 Illusion; draw-step trigger; -2; ultimate | te/popular_w04_v1.rs (3) | partial | TG-51 |
| The Wondrous Wasp | azm 2, dm 1 | 0/0 | flash flying; sting tap + lose abilities | te/eternal_cube_c7c_v1.rs:1023,1141,1649 | yes | X02, X08, TG-10..14 |
| Theorist's Sanctum | ac 2, dc 2 | 4/4 | behold or tapped; U; empower 2 | te/popular_w02_v1.rs | partial | TG-29/32 |
| Theorix Charm (w16) | dr 2 | 0/0 | tax counter; -2/-2; mill/draw | te/popular_w16_v1.rs (6) | yes | X06 |
| Thor, God of Thunder | 4c 1 | 0/0 | ETB exile/play; MV damage; Spider-Man copy | te/popular_w07_v1.rs:254-311 | yes | TG-01/08/25 |
| Thornspire Verge | jund 1 | 0/0 | R; G if Mountain/Forest | VERGES | yes | — |
| Three Steps Ahead | dc 2 | 18/18 | spree counter/copy/loot | te/popular_w06_v1.rs:495,546,693 | yes | X01, TG-02/23 |
| Tishana's Tidebinder | dm 2 | 3/3 | counter ability; same-incarnation ability loss | ts/standard_family_g_v1.rs:3383,3433; ts/standard_magezero_family_ef_v1.rs:101 | yes | X02, TG-08/09/12, Q1 |
| Torch the Tower | jund 4, bm 4 | 6/6 | bargain; 2/3 dmg; exile instead; scry | te/popular_w13_v1.rs:773-1029 | yes | X01, TG-40 |
| Uldaros Theorix (w16) | dr 2 | 1/1 | if-cast; per-type exile; free cast ≤ 6 | te/popular_w16_v1.rs (9) | yes | X01, TG-07 (+ known Bitter Triumph fix) |
| Umbral Collar Zealot | jund 4 | 0/0 | sac outlet; surveil | 2 tests | yes | — |
| Undercity Sewers | dc 1, dr 2 | 0/0 | tapped; surveil 1 | te/eternal_legacy_e2_v1.rs:293 + Conduit Pylons tests | yes | TG-29 (P3) |
| Wan Shi Tong, Librarian | dm 1 | 2/2 | flash; X counters/draws; opponent-search trigger | te/eternal_cube_c8c_v1.rs (2) | yes | TG-20/41/42 |
| Wastewood Verge | jund 1 | 0/0 | G; B if Swamp/Forest | VERGES | yes | — |
| Watery Grave | 4c 2, dm 4, dc 4, dr 4 | 4/4 | shockland | c2a | yes | D2, TG-34 |
| We Say Thee Nay! | dm 2 | 0/0 | teamwork; {2}/{4} tax | te/popular_w07_v1.rs:1106 | yes | D4, X06, TG-20 |
| Winternight Stories (w16) | dr 2 | 7/7 | draw 3, discard; harmonize | te/popular_w16_v1.rs (11) | yes | — |
| Witherbloom Charm | jund 2 | 1/1 | three modes | te/popular_w14_v1.rs:715 (6) | yes | TG-06/41 |
| Forest, Island, Mountain, Plains, Swamp | many | 0/0 | intrinsic mana only; not reviewed | — | — | — |

---

## 4. Residual risk

1. **Nothing was built or run.** Every finding comes from reading code, so the first step of each fix is a failing test. The bug list is not proof that the engine is otherwise 1:1.
2. **Cross-card coverage is targeted, not exhaustive.** Each card was checked clause by clause and ruling by ruling. Cross-card checks covered selected classes: copies of any kind, Wasp/Tidebinder ability loss, the +1/+1 replacement, life payment, token identity, linked-exile returns, counter taxes, Spell Snare MV, and land-type enablers. Of the roughly 10,000 cross-deck pairs, about 106 nonbasic pairs appear together in any test (H2's count, not verified). These were named and not traced:
   - Q's grant against the whole field.
   - Whether `is_copy` or `spell_copy_origin` exclusions in cast-state notes wrongly drop cast copies of cards (CR 707.12).
   - Kaito's ninjutsu identity.
   - Thor, Tablet and Cori permissions combined with Icetill Explorer.
   - Deadly Cover-Up name matching on DFC or prepare cards.
   - Three Steps Ahead copying a Spider-Man copy.
3. **Systemic patterns may have more members.**
   - X01's root (token identity read from the card definition) and X09's (ObjectId-only bindings) were grepped only along the paths these decks use.
   - D5 shows the raw-counter-write pattern exists elsewhere.
   - A follow-up sweep should grep for `def.is_token`, `CARD_DEFS[..].is_token`, `ResolvedSetEffect`, `object_ids.contains` and `plus1_plus1` writes.
4. **Payment model.** The engine has no mana-payment decision; players steer colors and sources only by floating mana. X04 and X06 are the cases where that breaks the rules. Other auto-payment choices are policy, not rules: for example Starting Town's life ability versus its colorless one, and Great Hall. Those were not traced.
5. **History-based checks.** `first_unearth_end_step`, and Lane W's fix that copies it, rely on `event_history` keeping at least one turn of events. Not verified.
6. **XMage cross-check limits.**
   - 13 azorius-control/selesnya classes were compared against oracle text, not read line by line.
   - Llanowar Elves was skimmed.
   - XMage lacks Q and Seasoned Cryomancer.
   - XMage's own bugs are noted where found: earthbend returns under the owner, and Tidebinder applies ability loss when it counters a delayed trigger.
7. **Lane w16 is still moving.** Deceit, Theorix Charm, Uldaros and Winternight were reviewed at w16 9a35e98 while a fixer works there. After w16 and w16b merge, re-check X01 for Uldaros copies, TG-07, and the Spider-Man/Deceit fix.
8. **Combat.** Only the Foundations combat path matches the rules. Configured Standard runners use it (H8-03 refuted), but nothing enforces that (D6).
9. **Frequencies are estimates from deck counts.** None were measured from game logs. Add counters to soak (task #14) for these conditions to get real rates and catch regressions:
   - a warped creature losing abilities;
   - Sage countered with its trigger pending;
   - bargain or blight with a token copy present;
   - Map explore with Michelangelo out;
   - a floated Cavern unit;
   - a tax counter with non-automatic sources untapped.
10. **Encoder (FlatV9) gaps were excluded** as known. X09's switch to `ResolvedObjectEffect` and X08's switch to `ResolvedObjectCantBeBlockedV1` change what the encoder sees; both variants are already encoded (`rl.rs:13326`, `13442`).

---

## Appendix A: Refuted findings (kept out of the plan)

| ID | Claim | Why refuted |
|---|---|---|
| B1-12 | No shockland test at exactly 2 life | `tests/eternal/eternal_cube_c2a_v1.rs:760-782` runs every shockland at 1 and at 2 life. Hallowed Fountain ruling R2 is tested at `1035-1048`. Only the generic "pay to 0, then lose at the SBA" path is untested, and that is not a meaningful gap. |
| B5-09 | Shoot the Sheriff has no behavioral test | `tests/standard/standard_magezero_catalog_v1.rs:1103` (`shoot_the_sheriff_spares_outlaws`) covers a Pirate, a changeling and a non-outlaw destroy. The CR 608.2b recheck can't happen in these decks. |
| H8-03 | Standard games may use legacy combat (fixed damage split, no first-strike priority) | Every configured Standard path enables Foundations combat: training through `pauper_london_v1.rs:298-322` (engine_windows → `enable_foundations_combat_v1`), and the harness through `new_with_public_shroud_v1`. Hardening item D6 remains. |

## Appendix B: Open rules questions

- **Q1. When Tidebinder counters warp's own delayed exile trigger, does the warped creature lose all abilities?**
  - The engine and XMage (`TishanasTidebinder.java`, via `game.getPermanent(stackObject.getSourceId())`) both say yes.
  - Under CR 603.7d, 113.7 and 400.7, the delayed trigger's source is the warp spell, so whether "an ability of a creature" was countered is arguable.
  - Get a judge ruling before writing a test that asserts either way. TG and Lane W test 4 avoid the question by removing Tidebinder in response.
- **Warp controller under CR 603.7d.** The controller should be the player who controlled the spell. It only matters with a control change, and none of these decks has one.
- **Sage LKI (X03)** is settled by CR 608.2h and 113.7a even without a Scryfall ruling. The engine is also inconsistent with its own Storm, Casualty and Replicate handling.

## Appendix C: Corrections the verifiers made that matter to test writers

- **Cori Mountain Monastery** enters untapped with a Plains or an Island, not a Mountain. **Mistrise Village**: a Mountain or a Forest.
- **Sagas are CR 715**, not 714. Use 715.2d, 715.3c, 715.4 and 704.5s.
- **Lively Dirge's spree costs** are +{1} (search) and +{2} (return).
- **Momo's ruling:** a first flier with no generic mana in its cost uses up the discount without reducing anything.
- **Quantum Riddler** applies to a whole draw instruction, not to each card drawn (ruling 3).
- **The Theorist** is a planeswalker, so it can't be Three Steps Ahead's copy target.
- **The Wasp targeting Emeritus triggers ward {2}.**
- **Uldaros** exiles one card per card type, total MV ≤ 6, so Cover-Up plus Hex works and Cover-Up plus Triumph doesn't.
- **Teamwork** is an additional cost (CR 702.194a).
- **Seam Rip's returned Aura**: its owner chooses the host.
- **Counter annihilation** is CR 704.5q.
- **Theorist's Sanctum** is an Island.
- **No Vehicle token** is in jund's deck.
- **Escape Tunnel's Tidebinder variant** must counter the creature's own landfall trigger; earthbent lands have no trigger to counter.

## Appendix D: ID crosswalk

- X01 = H3-01, B6-01, H3-04, C3-M1, C3-M3, C3-M4, C6-M1
- X02 = IH-01, IH-02, IH-05, H1-01, H1-03 (warp), H2-M1, B4-01, C4-M1, B6-02, C6-M2
- X03 = IH-03, IH-06, B6-03, C6-M3
- X04 = H8-02, C8-M1
- X05 = B7-01
- X06 = B1-02, C1-M1
- X07 = C7-M1, B7-T02 (Aura part)
- X08 = B4-02, C4-M2
- X09 = B6-04
- X10 = B1-01, B7-02, H8-01, C1-M3, C8-M2
- X11 = IH-04, H1-02, B4-03
- X12 = IH-07 note, H8-06 note, C8-M3
- D1 = H3-03; D2 = H3-02; D3 = B5-13; D4 = C2-M1; D5 = B7-01 corrected; D6 = H8-03
- TG-01..TG-52: source IDs are listed inline in §2.6.

The working card list with ruling counts and deck membership is at `/tmp/claude-0/s/870455235579/scratchpad/cards.txt`.
