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

---

# Round 2

## Lead rulings, round 2 (2026-12-13)

1. **Q2 is settled.** The printed card (TRK 165, image checked on Scryfall) and the Oracle text both say "You may cast the copy." Neither says "without paying its mana cost". The copy is a paid cast, made during resolution under CR 608.2g. Q's rulings 2 and 3 describe a free cast and do not apply to this card. The engine stays as it is, and the tests that pin the paid cast stay.
2. **Q3 is settled as reading (a) (lead ruling, 2026-12-18, confirmed by the user).** The rules text decides it; no judge is needed.
   - CR 506.4c: once the planeswalker leaves, the returned creature "continues to be an attacking creature, although it is not attacking any player, planeswalker, or battle."
   - CR 702.49c: Kaito "enters attacking the same player, planeswalker, or battle as the creature that was returned", and that is none.
   - Kaito's ruling 3: ninjutsu fixes what Kaito attacks ("This is a rule specific to ninjutsu; in other cases ... that creature's controller chooses"), so 508.4's controller choice, reading (c), does not apply.
   - CR 506.3c and 508.4a cover only a creature put onto the battlefield attacking a specific planeswalker that has left. Here no planeswalker is named, so reading (b) does not apply.
   - Result: Kaito enters tapped as an unblocked attacking creature (508.4d) attacking nothing. He deals no combat damage, and he is a legal unblocked attacker to return for another ninjutsu. This is the engine's current behaviour.
   - X14's fix keeps that: it applies only when the planeswalker was still on the battlefield at activation, using the capture-time marker. A test may now assert Q3. Lane C adds it if it is still open when the lane is reviewed; otherwise it is a follow-up in `tests/eternal/xcheck_combat_v1.rs`.
3. **X13 goes to lane A now.** The lane edits only `mana.rs` `plan_activation_mana_v1`. The other `mana.rs` functions belong to lane T. The hunks are disjoint, so I accept the parallel edit.
4. **X14 and X15 go to lane C now.** I accept that its `advance_step` hunk is disjoint from the other `engine.rs` hunks. X15's fix keeps the current skip when Foundations combat is off.
5. **D8 and D9 go to lane H now.** D8 covers all three sites. Its two `effect.rs` hunks are disjoint from R1's.
6. **Three test lanes start now:**
   - X7: TG-53 and TG-56.
   - X8: TG-54, TG-55 and TG-57, plus ignored tests for X16 and X17.
   - X9: TG-58, TG-59, TG-60 and TG-61.
   Every round-2 lane builds at low priority, so the round-1 fix lanes go first.
7. **X06 (lane P): I accept the critic's grafted design and plan (R2.6) with these answers to its open questions.**
   1. A new `Decision::ChooseManaPaymentV1` variant.
   2. The pruned exact reachability search.
   3. One composite preset for the December decks, "standard-december-rules-v1": the noncast payment window plus `loss_ends_game`. Under CR 104.2a, in a two-player game the game ends as soon as a player loses, so a player who has lost must never get a decision. Training adopts the preset when its design gate reopens. Training is on hold, and the gate reopens anyway for the encoder changes.
   4. Add a runtime-rules option to the `LimitedJsonlServerV1` reset request, so that the soak and the website play under the same rules as training.
   5. Accept that `uniform_legal_v1` behaves differently at tax and ward decisions.
   6. Mana that was floated before the window pays generic costs in the engine's fixed order. This is a model limit, recorded as D11: the engine, not the player, chooses which floated mana pays a generic cost.
   7. Show the tax amount ({2} or {4} for We Say Thee Nay!) to the policy. It is public information, so it goes in the next encoder round. This follows the standard the user set for Q's grant.
   8. Refuse in `set_runtime_rules_v1`; no activation cap.
   9. Not applicable now.
   10. Defer the cast-payment window (CR 601.2g-h). Record it as D12: with Sackville, a drain caused by a Treasure spent on a cast resolves below that spell instead of above it. Soak counts it.
   11. X16 is not deferred indefinitely. It becomes lane P2 after P merges, reusing P's machinery for casts made during resolution.
   Lane P starts after T, R1, encfill and encode merge.
8. **X17, D7 and D10 go to lane G after T and P merge.**
9. **Soak counters.** The counters from residual risk 9 and R2.8 go into the soak harness when the current soak run ends.

# Round 2 addendum (2026-12-13): residual risks 2 and 3, and the X06 design gate

Round 2 was read-only, like round 1. Six finder/verifier pairs covered these areas:
- **R2-F1:** Q's grant against the field, Kaito's ninjutsu identity, and Three Steps Ahead × Superior Spider-Man.
- **R2-F2:** cast permissions and cast methods (Thor, Tablet, Cori, Flashback, harmonize, impending, warp, prepare, Q, Uldaros, Icetill), and how cast copies are counted under CR 707.12.
- **R2-F3:** sweeps for the systemic patterns in residual risk 3 (token identity, ObjectId-only bindings, counter writes, name-keyed code, current-type reads).
- **R2-F4:** removal and targeting against special characteristics (hexproof, ward, uncounterable, indestructible, Torch's exile-instead, earthbend, linked exile, Spell Snare MV, prepared).
- **R2-F5:** Foundations combat from end to end.
- **R2-F6:** the payment model (residual risk 4).

A critic also reviewed the two X06 designs (R2.6).

Code references are to `/home/user/mtg-kernel_experiments/mtg-kernel` at c11d202. The integration HEAD a34e68a differs only in `src/popular_w16_v1.rs`, `src/eternal_cube_c7c_v1.rs`, `src/spell_costs_v1.rs` and `tests/eternal/popular_w16_v1.rs`. Every other file cited has the same line numbers at both commits. Nothing was built or run. Round-1 IDs (X01-X12, D1-D6, TG-01..52, Q1) are referred to, not repeated.

## R2.0 Summary

- **5 new engine bugs, X13-X17.** All are low or low-medium. None halts the engine, and none is in the Deceit/Spider-Man name-keyed class.
- **4 latent deviations, D7-D10.** None can be reached with the 141 mainboard cards, which puts them in the same class as D1 and D5. D6's wording is also refined.
- **9 new test gaps,** TG-53 to TG-61.
- **2 new open questions:** Q2 (is Q's copy cast free?) and Q3 (ninjutsu when the attacked planeswalker left before the activation).
- **Nothing was refuted.** R2-F5-03 is a duplicate of D6, and four items were merged across finders (Appendix R2-A).
- **Residual risks 2 and 3 are closed** for every path these decks reach (R2.7).
- **Training gate:** keep training on hold until X01-X05 land, as round 1 said. Add two items to that gate:
  - Settle Q2. If the rulings are right, Q (jund) is an order of magnitude stronger than the engine plays it.
  - Fix X13. It is an auto-pay trap on a main line of three Dimir decks, the same kind of trap as X04.
  - X14-X17 and D7-D10 do not block training.

### Ranked findings (severity × frequency in games between these decks)

| Rank | ID | Kind | Sev | Frequency | Cards / matchups | Verification | Lane |
|---|---|---|---|---|---|---|---|
| 1 | X13 | payment trap (the outcome is legal) | low-med | common | Restless Reef (dm 2, dc 1, dr 4), Soulstone Sanctuary (dm 2), Great Hall (4c 4, dc 1) and Restless Anchorage (ac 1), animated with auto-pay | CONFIRMED: traced by the verifier; engine.rs:13809-13815, mana.rs:2216-2244 and the Reef recipe re-read during synthesis | T (scope addition) or A |
| 2 | X14 | bug | low | rare | Kaito (dm 4) ninjutsu returning an attacker of The Theorist (ac 4, dc 4, dr 2), a Jace token or an opposing Kaito, when that planeswalker leaves before the ninjutsu resolves | CONFIRMED by two finders and two verifiers (R2-F1-02, R2-F5-02) | C |
| 3 | X15 | deviation (step sequence) | low | occasional | Any attacker, when every declared attacker is killed by an instant in the declare-attackers step | CONFIRMED (R2-F5-01) | C |
| 4 | X16 | bug (X06 class) | low | rare | A Q (jund 1) copy whose cost needs a Treasure, Gene Pollinator, Starting Town's colored mana or a Verge's second color | CONFIRMED at the offer gate (re-read during synthesis); the staged payment itself is PLAUSIBLE (not stepped through) | P (scope decision) |
| 5 | X17 | deviation | low | very rare | Tablet of Discovery's permission (4c 4) plus the card Flashback (4c 2) on the same instant or sorcery in the graveyard | CONFIRMED (R2-F2-03) | G |
| — | D7-D10 | latent | low | zero in these decks | see R2.2 | 3 CONFIRMED, D10 PLAUSIBLE | H, G |
| — | Q2, Q3 | open questions | — | — | see R2.3 | — | lead |

Test-gap tiers:
- **P1:** TG-53 (Kaito's ninjutsu, a common line) and TG-60 (guards Lane W's rewrite).
- **P2:** TG-54, TG-56, TG-59.
- **P3:** TG-55, TG-57, TG-58, TG-61.

## R2.1 New bugs

### X13. The auto-payer taps a manland to pay for its own animation.

**Source:** R2-F6, item M1 that its verifier found.

**Cards:**
- Restless Reef {2}{U}{B} (dm 2, dc 1, dr 4).
- Soulstone Sanctuary {4} (dm 2). Its vigilance doesn't help once it is tapped.
- Great Hall of the Biblioplex {5} (4c 4, dc 1).
- Restless Anchorage {1}{W}{U} (ac 1).

**Expected:**
- CR 601.2g-h and 602.2b: the player chooses which mana abilities to activate. Tapping Restless Reef for mana to pay its own animation is legal, so the engine breaks no rule.
- No real player does it, though. A tapped creature can't be declared as an attacker (CR 508.1a) or a blocker (509.1a), so the animation is wasted.
- Today a player can get any other payment only by floating mana first. Auto-pay is the obvious action, and it is a trap, as X04 is.

**Engine:**
- `validate_cost_component_choices_v1` reserves the source only for `CostComponent::Tap` (engine.rs:13809-13815). It feeds `try_pay_cost_components_spending_mana` (engine.rs:13860-13906). The castability check does the same (engine.rs:12955-12965).
- `plan_activation_mana_v1` (mana.rs:2216-2244) calls `can_pay_excluding_sources(.., excluded=[])` for a non-creature source with no restricted pool. That reaches `plan_excluding_sources_v1` (mana.rs:1696-1705), whose `gather_sources` walks the battlefield in entry order (mana.rs:1490).
- The pip loop takes the first source that can make the color (mana.rs:2002-2040). The generic loop taps in index order (mana.rs:2171-2181). The Restless lands enter tapped and are usually played early, so they usually come first.
- The Reef recipe is `ManaCost("{2}{U}{B}")` plus `AnimateSource`, with no {T} (`/home/user/mtg-kernel_experiments/build_support/standard_lands_v1.rs:415-423`).
- The only animation test floats its mana first (`tests/eternal/popular_w05_v1.rs:523-531`).

**Tests** (`tests/eternal/xcheck_autopay_v1.rs`):
1. P0 is dimir-reanimator, in main phase 1 with an empty pool. P0's battlefield, in this entry order: Restless Reef (entered on an earlier turn), Island, Swamp, Watery Grave and Undercity Sewers, all untapped. Activate the Reef's animation without floating mana and let it resolve. Assert the Reef is untapped, is a 4/4 deathtouch Shark, and is among the declare-attackers candidates. Today it is tapped.
2. Variants:
   - Soulstone Sanctuary first in order, plus 4 lands; activate {4}.
   - Great Hall first in order, plus 5 lands; activate {5}, then repeat with an instant-speed animation to block on the opponent's turn.
3. Fallback: with exactly four lands, the Reef among them, the activation is still offered and taps the Reef, because no other payment exists.
4. Control: float U, B, C, C from the other four lands first. The Reef stays untapped; this already works today.

**Likely fix:** when the activated ability's source is itself a mana source, plan the payment with the source excluded first. Fall back to the plan that includes it only when no other plan exists. Put this in `plan_activation_mana_v1` (mana.rs only), so the castability check and the payment agree.

**XMage:** a human picks the mana. XMage's AI payer was not compared.

**Lane:** T owns mana.rs, so give X13 to T as a one-function scope addition. If T can't take it, a short follow-up lane A starts after T merges and lands before P branches.

### X14. Ninjutsu puts its creature into combat attacking a planeswalker that has left the battlefield.

**Sources:** R2-F1-02 and R2-F5-02 (two finders, two verifiers).

**Cards:**
- Kaito, Bane of Nightmares (dm 4).
- Planeswalkers dimir-midrange can attack:
  - The Theorist (ac 4, dc 4, dr 2).
  - Jace planeswalker tokens created by empower (Countersculpt, Jace's Machinations, Theorist's Sanctum; ac, dc).
  - An opposing Kaito in the dm mirror.
- Ways the planeswalker leaves: Bitter Triumph (dm 2), or the opponent's own sacrifice or bounce.

**Expected:**
- CR 702.49c: "The creature put onto the battlefield with the ninjutsu ability enters attacking the same player, planeswalker, or battle as the creature that was returned to its owner's hand."
- CR 508.4a: "The same is true if a creature would be put onto the battlefield attacking a planeswalker or battle and that permanent is no longer on the battlefield, is no longer a planeswalker or battle, is a planeswalker that is no longer controlled by a defending player..." Such a creature "is put onto the battlefield but is never considered an attacking creature."
- So when the planeswalker leaves between the activation and the resolution, Kaito enters tapped and not attacking. He is not an "unblocked attacker" for a second ninjutsu, and he deals no combat damage.

**Engine:**
- `try_put_ninjutsu_source_onto_battlefield_attacking` commits the zone change, taps Kaito and runs `combat.attackers.push(source)` with no condition (engine.rs:36981-37038; the push is at 37036).
- `EffectOp::PutSourceOntoBattlefieldTappedAndAttacking` (effect.rs:25144-25159) then calls `attack_target_v1::inherit_ninjutsu_target` (attack_target_v1.rs:224-238). It passes the link captured at activation (engine.rs:43990-43996), recorded at 44163-44168 through `standard_cards_v1::record_ninjutsu_target` and read at standard_cards_v1.rs:6932. Nothing checks that the link is still live.
- Nothing prunes `planeswalker_attacks` when a planeswalker leaves. Its only writers are attack_target_v1.rs:160, 216 and 235.
- Damage is already right: `damage_recipient` (attack_target_v1.rs:192-209) returns None for the departed incarnation (CR 506.4c).
- `unblocked_attacker_return_candidates` (engine.rs:12216-12245) filters `combat.attackers` only by blocked status, so it offers the not-really-attacking Kaito as the cost of a second ninjutsu.
- No test covers it. The only test of ninjutsu against a planeswalker (`src/engine/t17_r12_source_tests.rs:632`) uses a live Karn.

**Tests** (`tests/eternal/xcheck_combat_v1.rs`):
- Setup: P0 is dimir-midrange and P1 is dimir-control. P1 controls The Theorist. P0 attacks The Theorist with Spyglass Siren and attacks P1 with Dream Beavers. P1 declares no blocks.
- In the declare-blockers step, P0 activates Kaito #1's ninjutsu, returning Siren. Priority returns to P0 (engine.rs:44153-44154).
- Holding priority, P0 casts Bitter Triumph on The Theorist and pays 3 life (not the discard, so the second Kaito stays in hand). Triumph resolves, then the ninjutsu resolves.
- Give P0 at least 8 mana (Triumph {1}{B} plus two ninjutsu at {1}{U}{B}), or force the pool.
- Assert:
  - Kaito #1 is on the battlefield and tapped.
  - Kaito #1 is not in `combat.attackers` and has no planeswalker link.
  - The only ninjutsu candidate for Kaito #2 is Dream Beavers.
  - Kaito #1 deals no combat damage.
- Regression: a live Theorist still loses 3 loyalty to a ninjutsu Kaito (TG-53(a)).
- Do not assert the Q3 variant (the planeswalker left before the activation) until it is ruled.

**Likely fix** (it needs no edit to engine.rs or effect.rs):
- In `attack_target_v1::inherit_ninjutsu_target`, check before linking that the target incarnation:
  - is on the battlefield with the same zone-change count;
  - is still a planeswalker;
  - is still controlled by the defending player.
- If any check fails, remove the attacker from `combat.attackers` and `blocked_by` and return. Kaito stays on the battlefield tapped; CR 508.4a takes away only the attacking status. effect.rs calls `inherit` only after the push, so the state at the end of the resolution is right.
- The fix depends on Q3:
  - If Q3 is ruled "Kaito attacks nothing", the check must spare links that were already dead at activation. Add a capture-time marker in `standard_cards_v1::record_ninjutsu_target` with `#[serde(default)]`, so existing snapshots don't change.
  - If Q3 is ruled "not attacking", the one check covers both cases.
- Every ninjutsu card uses this path. Kaito is the only one in these decks.

**XMage:** XMage has the same bug.
- `NinjutsuAbility` records `getDefenderId(returned)`.
- `Combat.defenders` is never pruned when a planeswalker dies; Combat.java writes it only at lines 90, 193, 1484, 1546 and 1550.
- `addAttackerToCombat` (Combat.java:1576-1605) then builds a combat group against the stale UUID.
- XMage gets phase-out and control change right, because there it clears the defender.

**Frequency:** rare. dm must attack a planeswalker, ninjutsu off that attacker, and the planeswalker must leave before the ninjutsu resolves. The wrong state affects play only through a second ninjutsu in the same step, combat-state invariants and the encoder.

### X15. The engine skips the declare-blockers and combat-damage steps once every declared attacker has left.

**Source:** R2-F5-01.

**Cards:** any attacker in the ten decks, killed in the declare-attackers step by instant-speed removal: Bitter Triumph, Sear, Torch the Tower, Shoot the Sheriff, Break Under Pressure, Feed the Cycle, Erode, Get Lost or Jeskai Revelation.

**Expected:** CR 508.8: "If no creatures are declared as attackers or put onto the battlefield attacking, skip the declare blockers and combat damage steps." Once an attacker has been declared, both steps happen (506.1), and the active player gets priority in each (509.2, 510.3).

**Engine:**
- `advance_step` (engine.rs:33299-33307) sets `next = Step::EndCombat` when every entry of `combat.attackers` fails `is_still_in_combat` (engine.rs:36627).
- A dead attacker is removed from that list at once (event.rs:10142-10144 → `CombatState::remove_from_combat`, engine.rs:1674). The list ends up empty, so `.all(..)` is trivially true.
- The comment at engine.rs:33278-33298 says the skip was added to match XMage in a Pauper replay (`game_20260713_002153_0010.txt`).
- Effect: two priority windows are dropped, and the sequence of steps and decisions differs from the CR. Outcomes don't change: no December card acts in those two steps specifically. An oracle grep for blockers, combat-damage-step and end-of-combat text finds only Escape Tunnel, Kaito, Meltstrider's Resolve, Mossborn Hydra and Obsessive Pursuit, and none of them applies here.

**Tests** (`tests/eternal/xcheck_combat_v1.rs`):
1. Foundations combat is on. P0 declares a 2/2 as its only attacker. In the declare-attackers priority window, P1 casts Bitter Triumph on it, paying 3 life or discarding a spare card. The 2/2 dies, and both players pass with an empty stack.
2. Assert the step is DeclareBlockers, with an empty block declaration and P0 holding priority. Next, the step is CombatDamage, with P1's life unchanged and no damage events. Then the step is EndCombat.
3. Pin: with Foundations combat off (the Pauper parity path), the skip still happens.
4. If the attackers leave during the declare-blockers step, the game still goes to CombatDamage. This is already right.

**Likely fix:**
- Keep the skip only when `state.engine.combat.foundations_v1.is_none()`, so legacy replay parity is unchanged.
- Under Foundations combat, skip only if no creature was declared or put onto the battlefield attacking this combat. `combat.attackers` drops dead entries, so get this from `event_history` (a `DeclaredAttacker` event this combat; emitted around engine.rs:41322-41710) or from a new `CombatState` flag with `#[serde(default)]`.

**XMage:** the same deviation. `DeclareBlockersStep.skipStep` and `CombatDamageStep.skipStep` return `Combat.noAttackers()` (Combat.java:1799). XMage is not the source of truth over CR 508.8.

**Frequency:** occasional.

### X16. Q's copy is cast with no chance to activate mana abilities.

**Source:** R2-F6, item M2 that its verifier found. It was traced to the offer gate; the staged payment itself was not stepped through.

**Cards:** Q, Stacking the Deck (jund 1). Jund's non-automatic mana sources:
- Treasure (Greedy Freebooter, Smaug, Sackville).
- Gene Pollinator (4).
- Starting Town's pay-1-life colored mana (4).
- The second color of Blazemire, Thornspire and Wastewood Verge.

**Expected:**
- CR 707.12: casting a copy "follows steps 601.2a–h".
- CR 601.2g: "the player then has a chance to activate mana abilities."
- CR 605.3a: mana abilities can be activated "in the middle of casting or resolving a spell or activating or resolving an ability."

**Engine:**
- `q_copy` offers `ChoiceV1::QCastCopy` only when `resolution_cast_v1::can_cast_exiled_without_mana` holds (`src/popular_w14_v1.rs:705-717`; `src/resolution_cast_v1.rs:397-460`). That check quotes the payment with the ordinary planner, which sees only automatic sources and the pool (mana.rs:1478-1682).
- If the quote fails, `cease_copy` runs at once. The hand card exiled as the cost is gone, and the copy is never cast.
- Even when the cast is offered, `decision_offers_v1` accepts mana actions only under `Decision::CastSpellOrPass` (engine.rs:2106-2132). No mana ability can be activated during the staged cast.

**Workaround and why it isn't equivalent:** the player can float mana before activating the granted ability. But if Tishana's Tidebinder (dm 2) counters that ability, or the player then declines the cast, the Treasure is already sacrificed or Pollinator already tapped.

**Tests** (`tests/eternal/xcheck_q_copies_v1.rs`; ignored until fixed):
- P0 is jund, in main phase 1 with an empty pool. Q's grant is forced onto an exiled Torch the Tower ({R}). P0 controls an untapped Gene Pollinator that is not summoning-sick and one untapped Forest. P0 has no other red source and one card in hand.
- Activate the grant and let it resolve.
- Expected: P0 may activate Pollinator (tapping the Forest) for {R}, cast the copy and target a creature. Today nothing is offered and the copy ceases.
- Variants: a Treasure plus a Swamp; Starting Town plus a Forest.
- Control: float {R} first, and the cast is offered.

**Likely fix:** this is a mana payment for a cast made during resolution (CR 608.2g). The X06 critic recommends deferring the general cast-payment window (R2.6). Two options:
- (a) Make P's window, with its activator and admission rules, also serve casts made during resolution. Its reachability check must then handle colored pips.
- (b) Defer X16 together with the cast-payment window, and count it in soak.

If Q2 is ruled "free", the only mana left to pay here is Lively Dirge's spree surcharges ({1} and {2}).

**XMage:** XMage has no Q.

**Frequency:** rare. Q is a 1-of, and most copies can be paid from automatic sources.

**Lane:** P, as a scope decision (open question 11). Files: `src/popular_w14_v1.rs` (owned by encfill), `src/resolution_cast_v1.rs`, and engine.rs:2106-2132 (inside P's hunk).

### X17. A graveyard card with both a cast permission and flashback can be cast only with flashback.

**Sources:** R2-F2-03, plus its printed-keyword twin R2-F2-M1 (zero frequency; fix both together).

**Cards:** Tablet of Discovery (4c 4) mills a card and grants "You may play that card this turn". The card Flashback (4c 2) then gives that same instant or sorcery flashback. Example: Sear, which has no printed flashback.

**Expected:**
- CR 702.34a: flashback is an alternative cost ("by paying [cost] rather than paying its mana cost"). The card is exiled only if the flashback cost was paid.
- CR 601.2b and 118.9a: the caster chooses whether to use an alternative cost.
- So P1 may cast the card through Tablet's permission for its mana cost, and it then goes to the graveyard. That matters in 4c, because Thor can later exile a graveyard instant and recast it.

**Engine:**
- `granted_graveyard_cast_method_v1` (engine.rs:18554-18590) returns Flashback whenever `eternal_lurrus_v1::flashback_granted` holds (18568-18573). It returns before it checks `graveyard_permission_zone_change_count` (18576-18580), which reads Tablet's `standard_v1.graveyard_casts` entry (popular_w07_v1.rs:378-385).
- At announcement (engine.rs:42282-42303), `graveyard_permission` is None unless the granted method is Normal. The route then becomes `GraveyardFlashback` (engine.rs:42356).
- `Action::CastSpell(ObjectId)` carries no method, and the castable list (engine.rs:19174-19182) uses the same helper. The player has no way to choose.
- Twin: `unambiguous_graveyard_cast_method` (engine.rs:18505-18514) forces printed flashback, escape or harmonize, and never considers a permission. No December card can reach this: nothing grants a graveyard permission to Practiced Offense, Daydream, Esper Origins or Winternight Stories.

**Tests** (in X8's file; ignored until fixed):
- P1 is 4c-control, in main phase 1 with an empty stack. Sear is on top of P1's library, and P1 has enough mana.
- P1 casts Tablet; its ETB mills Sear. P1 casts Flashback targeting Sear and lets it resolve.
- P1 casts Sear from the graveyard at an opponent's creature.
- Expected: both routes are offered. The Normal route leaves Sear in the graveyard; the flashback route exiles it. Today only flashback is offered.

**Likely fix:** when both a permission route and an alternative-cost route apply, stage a cast-mode choice at announcement. Reuse the ChooseCastMode stage that evoke and warp already use. Apply the same choice to the printed twin.

**XMage:** not traced line by line. Tablet uses `makeCardPlayable`, and Flashback adds a separate `FlashbackAbility`. XMage normally lists each castable SpellAbility on its own, so the player would get the choice.

**Frequency:** very rare. The natural line (cast the milled card, then Flashback it) is unaffected, because by then the card is a new object. The cost is the same either way; only where the card ends up differs.

**Lane:** G, after T and P merge. The change touches the cast-announcement path and the action surface, which P also changes.

## R2.2 Latent deviations (zero frequency in these decks; same class as D1 and D5)

### D7. Impending, disguise, web-slinging and dash are allowed only from hand.

- **Source:** R2-F2-02 and R2-F2-M2.
- **Rule:** 702.176a, 702.168a ("functions in any zone from which you could play the card"), 702.188a and 702.109a. Only warp says "from your hand" (702.185a).
- **Engine:**
  - engine.rs:14871-14873 (`ImpendingFromHand`, `DisguiseFromHand`);
  - engine.rs:14880 (`WebSlingingV1`);
  - engine.rs:14903 (`DashV1`).
- **Fix:** allow every zone the card may be cast from. Warp stays hand-only. Free casts still refuse alternative costs (118.9a).
- **XMage:** `ImpendingAbility` uses Zone.ALL.
- **Lane:** G.

### D8. Three token-identity reads still use only the definition's `is_token` (lead ruling 3).

- **Source:** R2-F3-02.
- **Rule:** 111.1, 108.2 and 700.11.
- **Engine:**
  - effect.rs:7488 (`surveil_top_card`);
  - effect.rs:21294 (`matching_graveyard_bindings`; its only user is Masked Vandal, which is not a December card);
  - standard_keywords_v1.rs:473 (`record_descended_zone_change_v1`; the flag lasts the whole turn in `state.descended_v1`).
- **Fix:** `|| live.v4.is_token` at each site.
- **Lane:** the two effect.rs hunks go to R1 if R1 is still open, otherwise to H after R1 merges. The standard_keywords_v1.rs hunk goes to H.

### D9. The Naked Time's chapter II delayed trigger is dropped while the Saga card is on the stack.

- **Source:** R2-F3-03.
- **Rule:** 603.7b, 603.7e and 113.7a.
- **Engine:**
  - `spell_delayed_source` returns None for Zone::Stack (eternal_pauper_e8b_v1.rs:428-445). Callers are at 1554-1588.
  - The Naked Time hook is at popular_w13_v1.rs:245-255 and 866-875.
  - The same helper exists at eternal_legacy_e7a_v1.rs:2561 and eternal_lurrus_v1.rs:1167.
- **Fix:** drop the stack exclusion, or fall back to the recorded source contract. Check the two other copies in the same pass, and fix them only where the same stack case applies.
- **Repro:** P0 resolves chapter II. Nurturing Pixie bounces the Saga and P0 recasts it. While the Saga is on the stack, a test helper moves a creature onto P0's battlefield.
- **Lane:** H.

### D10. An aborted cast through a permission loses the permission. (PLAUSIBLE)

- **Source:** R2-F2-04.
- **Rule:** 734.1-734.2 and 601.2e (not 726, which is the monarch).
- **Engine:**
  - `materialize_aborted_cast_v1` (engine.rs:43684) adds 1 to the card's zone-change count at 43744, on top of the 1 from `move_to_stack` (44751). The card comes back two generations newer.
  - Only Adventure and plot state are restored (43757-43769).
  - `active_permission_for` requires the generation to match (19287-19300), so the PlayPermission or Tablet grant is lost.
  - None of the 21 production `abort_cast` sites was found reachable by a player.
- **Fix:** re-stamp the `exile_play_permissions` and `graveyard_casts` entries on abort.
- **Test:** force an abort by tampering, as the test near engine.rs:62015-62039 does, then assert the card is still castable.
- **Lane:** G.

### D6 refinement (from R2-F5-03)

- **What:** the legacy London branch, which has no Foundations combat, is taken whenever neither seat is EngineWindowsV1: HarnessV2, ActionWindowsV1 or ActionWindowsEndStepV1 (priority_action_windows_v1.rs:36-53). Mixed seats, and EngineWindowsV1 without Limited40V1, are refused rather than demoted (pauper_london_v1.rs:298-307).
- **Engine:** `src/rl_session/pauper_london_v1.rs:333-344`.
- **Fix:** D6's guard (refuse Standard top-10 decks unless `foundations_v1` is Some) covers every case.
- **Lane:** deferred, as before.

## R2.3 Open questions (add to Appendix B)

**Q2. Is Q's copy cast without paying its mana cost?**

- **Oracle text:** "...Create a copy of this card. You may cast the copy. ..." It says nothing about not paying. Scryfall, `data/standard_top10_202612_v1/missing_oracle_20261212.json` and the pinned oracle file all agree.
- **Rulings 2 and 3 (2026-10-07):** they are the standard rulings for "without paying its mana cost": no alternative costs, mandatory additional costs still paid, X=0. They change nothing for a paid cast.
- **The engine follows the oracle text** (the copy is paid for):
  - `src/popular_w14_v1.rs:672-717` and 737-753 (`is_paid_copy_cast`);
  - `src/eternal_cube_c7a_v1.rs:902-908` (`is_chandra_paid_cast`);
  - engine.rs:42461-42469 (`without_mana_cost` is false);
  - `src/resolution_cast_v1.rs:84-115` and 321-324 (`chandra_alt` allows `def.alt_cost`).
- **Tests that pin the paid reading:** `tests/eternal/popular_w14_v1.rs:1998`, 2069, 2256 and 2278.
- **What changes between the readings:**
  - In jund, only whether the mana cost is paid. No jund nonland card has {X} or an alternative cost, and Lively Dirge's spree and Torch's bargain stay payable either way.
  - X=0 and "no alternative costs" matter only when Superior Spider-Man copies Q (for example, Deceit's evoke).
- **Weak evidence for the oracle text:** a free cast with no per-turn limit would be far above the power of a 4-mana card that the top list runs as a 1-of.
- **XMage:** no Q.
- **A small difference that nothing can observe:** the engine ceases an uncast copy at once; ruling 4 says it ceases at the next state-based-action check.
- **Action:** a person checks Gatherer or the printed card before training.
  - If the oracle text stands, mark rulings 2 and 3 as not applicable in the data, so that later agents don't "fix" the engine toward them.
  - If the copy is free, open a fix lane after encfill merges (it owns popular_w14_v1.rs). Use Uldaros's `form_allowed_for` path as the template: 608.2g timing, no alternative costs, X=0, additional costs kept. `can_cast_exiled_without_mana` must stop requiring the copy to be affordable, and `is_chandra_paid_cast` must exclude Q copies. Rewrite the four tests above.

**Q3. Ninjutsu off an attacker whose planeswalker left before the activation.**

- **Example:** The Theorist dies to combat damage. Kaito then ninjutsus in during the combat-damage step or the end-of-combat step, which Kaito's ruling 5 allows.
- **The rules:**
  - CR 506.4c: the returned creature "continues to be an attacking creature, although it is not attacking any player, planeswalker, or battle."
  - CR 702.49c then tells Kaito to copy a target that does not exist.
- **Possible readings:**
  - (a) Kaito is attacking but attacks nothing. This is what the engine does today, and he deals no damage.
  - (b) CR 508.4a applies by analogy, and Kaito is not attacking.
  - (c) CR 508.4's default applies, and Kaito's controller chooses what he attacks.
- **Action:** get a judge ruling before any test asserts an answer. The shape of X14's fix depends on it.
- **Settled 2026-12-18 as reading (a).** See round-2 lead ruling 2.

## R2.4 New test gaps

These need tests only. "corr" means the verifier's correction is applied, and the corrected version is the one written here.

**TG-53 (from R2-F1-03, corr; P1). Kaito's ninjutsu branches that TG-26 doesn't reach.** P0 is dm, P1 is dc.
- (a) Siren attacks The Theorist, and P1 doesn't block. Kaito's ninjutsu returns Siren. Assert:
  - `attacked_planeswalker(Kaito)` is the Theorist link;
  - Kaito is tapped, in `combat.attackers` and unblocked;
  - his 3 combat damage removes 3 loyalty, and P1 loses no life;
  - P0's Enduring Curiosity draws nothing for Kaito;
  - Kaito has no `DeclaredAttacker` event, so no attack trigger fires.
- (b) In main phase 2, the ninjutsu Kaito can activate +1.
- (c) On P1's turn he is a planeswalker with loyalty 5 that can be attacked and targeted.
- (d) On P0's next turn, Kaito #1 attacks as a creature. Kaito #2's ninjutsu returns him; Kaito #2 enters with 4 loyalty and can activate an ability.
- Don't repeat what is already pinned:
  - entry with 4 loyalty, creature status, and 3/4 with hexproof (`tests/standard/standard_magezero_family_ef_v1.rs:17-36` and 63-78; `src/flat_v9_live_guard_tests.rs:124-128`);
  - the path where Kaito attacks a player (TG-26).
- If test lane X3 is still open, it may take TG-53 so it can share TG-26's helpers.

**TG-54 (from R2-F1-05, corr; P2). A Q copy cast outside a main phase, over a non-empty stack (CR 608.2g).**
- The grant is on Greedy Freebooter ({B}), and P0 has {B}. In P0's combat, after blockers, with P1's instant on the stack, P0 activates the grant.
- Assert the QCastCopy offer appears. This exercises the timing projection in `can_cast_exiled_without_mana` (`src/resolution_cast_v1.rs:397-460`).
- Assert the copy goes on the stack above P1's spell and resolves first, as a token that is summoning-sick and not attacking. Then P1's spell resolves.
- Every existing Q test starts in main phase 1 with an empty stack (`tests/eternal/popular_w14_v1.rs:1856-1884`).

**TG-55 (from R2-F1-04(a), corr; P3). Superior Spider-Man copies Q.** P0 is dr, P1 is jund.
- Q is in P1's graveyard. P0's library holds N lands plus exactly one nonland card, Bitter Triumph, as the `q_grants` helper builds it (`tests/eternal/popular_w14_v1.rs:1845-1852`). Q's ETB shuffles first, so stacking the library order does nothing.
- Assert:
  - the Spider-Man is named Superior Spider-Man, is 4/4 and has Q's ETB;
  - Q has been exiled from P1's graveyard;
  - after the shuffle, every land above Bitter Triumph is exiled;
  - Bitter Triumph's exiled incarnation holds the grant;
  - only P0 can activate the grant, and only on P0's turn.

**TG-56 (from R2-F1-06; P2). Kaito's emblems and an animated Soulstone Sanctuary.**
- P0 has two Kaito emblems and an animated Soulstone. The {4} animation has no duration.
- Assert Soulstone is 5/5 on both players' turns. Kaito is 5/6 on P0's turn and not a creature on P1's turn.
- The Soulstone recipe is at `/home/user/mtg-kernel_experiments/build_support/standard_lands_v1.rs:337-339`.

**TG-57 (from R2-F3-01, corr; P3). Three Steps Ahead's {3} mode copies an animated land.** Only dimir-control can reach this.
- (a) Animated Restless Reef. The token is a land and not a creature. It enters tapped (the copied definition's `enters_battlefield_tapped`) and has no deathtouch. The original Reef is still a Shark.
- (b) Great Hall animated with {5}, which has no duration. Three Steps Ahead is itself an instant, so after it resolves the original Great Hall is 3/4. The token is an untapped land that is not a creature and has no trigger. A second instant makes the original 4/4 and does nothing to the token.
- The general property is already pinned for Electroduplicate (`src/effect/electroduplicate_v1_tests.rs:578-591`). This test covers the w06 `copy_target` producer.

**TG-58 (from R2-F4-01, corr; P3; extends TG-36 and TG-43). Torch the Tower's exile-instead.**
- (a) An unbargained Torch kills mg P1's Forest, earthbent 2 by Ba Sing Se (a 0/0 with two counters). The Forest is exiled, then returns tapped under P1's control as a new land that is not a creature, and landfall triggers.
- (b) A bargained Torch deals 3 damage and kills dm's Enduring Curiosity. Curiosity stays in exile, and no return trigger is created.
- The general ordering (an exile caused by a replacement still returns an earthbent land) is already tested at `tests/eternal/eternal_cube_c9a_v1.rs:1188-1201`. This test pins Torch's own `TorchedV1` link and its keying on the zone-change count.

**TG-59 (from R2-F4-02, corr; P2/P3; extends TG-49 and TG-50). A prepared creature re-enters from exile.**
- ac P0's Seam Rip exiles mg P1's prepared Carnivorous Cultivator. Its Enroot copy ceases; that part is already covered generically at `tests/eternal/eternal_vintage_e7b_v1.rs:1378-1393`.
- Move Seam Rip off the battlefield with a forced zone change. No December card does this in games between these decks.
- Assert Cultivator returns as a new object, prepared, with exactly one new castable Enroot copy (`note_entries`, eternal_vintage_e7b_v1.rs:2745-2760).
- Repeat with Pinnacle Starcage.
- No existing test re-prepares a creature that enters from a zone other than the stack.

**TG-60 (from R2-F4-M1; P1). A warped creature exiled by removal gets no cast permission.**
- (a) azm P0 warps Starfield Shepherd. P1 (bm) kills it with an unbargained Torch, so it is exiled instead. Assert:
  - `v4.warped_v1` is false and `exile_play_permissions` has no entry for it;
  - at P0's end step, warp exiles nothing and creates no permission;
  - Shepherd is not castable on P0's next turn.
- (b) The same, but Torch is cast during P0's end step with the warp trigger on the stack. The trigger resolves and does nothing.
- (c) 4c's Inevitable Defeat on a warped Mightform Harmonizer gives the same result. Also assert P0 loses 3 life and P1 gains 3.
- The engine is right today: effect.rs:24705-24735 grants the permission only after its own exile, and a zone change clears the warp flag (state.rs:516, 531-541). The test guards Lane W's rewrite, so it belongs in `tests/eternal/xcheck_warp_v1.rs`; Lane W can add it now. Fallback: X9 adds it after W merges.

**TG-61 (from R2-V1-M1(iii); P3). Deadly Cover-Up naming a prepare card.**
- dc P0 casts Deadly Cover-Up with evidence 6. P1 has an Emeritus of Ideation in its graveyard, one in hand and one in its library. P0 chooses the one in the graveyard.
- Assert all three are exiled, P1 draws 1, and P1's library is shuffled.
- The code reads correct: `cover_matches` (`src/popular_w07_v1.rs:954-967`) compares `object_name`, which defaults to the card's registry name, i.e. its front-face name (build.rs:4939-4987).

## R2.5 Lanes and file matrix

Lanes running now, and the files they own:
- **W:** trigger.rs.
- **T:** engine.rs (its listed hunks), eternal_cube_c4b_v1.rs, legend_rule_v1.rs, eternal_cube_c8b_v1.rs, mana.rs and e3.rs.
- **R1:** effect.rs, banishing_light_v1.rs and linked_aura_*.
- **R2:** event.rs and eternal_pauper_pf2a_v1.rs.
- **P:** effect.rs, mana.rs and engine.rs, after T and R1.
- **X1-X6:** one test file each.
- **soak:** may touch any file.
- **w16b:** eternal_cube_c7c_v1.rs and the engine.rs payment notes.
- **encode and encfill:** FlatV9 (rl.rs, rl_session.rs, expanded_deck_training_v1.rs, popular_w14_v1.rs).

Round-2 lanes:

| Lane | Items | Files it may edit | Starts |
|---|---|---|---|
| **C** combat | X14, X15 | `src/attack_target_v1.rs`; `src/standard_cards_v1.rs` (`record_ninjutsu_target` only, and only if Q3 needs the marker); `src/engine.rs`, only the `advance_step` hunk at 33276-33310; new `tests/eternal/xcheck_combat_v1.rs` | X14 now. X15 now if the lead accepts disjoint hunks in engine.rs; otherwise after T merges. T's nearest hunks are at 20693-20735 and 39770-39800; P's planned hunks are at 430-479, 2132, 19441, 24093-24105 and 38173-38282; w16b edits only payment notes |
| **H** hardening | D8 (standard_keywords_v1.rs part), D9 | `src/standard_keywords_v1.rs` (460-488); `src/eternal_pauper_e8b_v1.rs`; `src/eternal_legacy_e7a_v1.rs` and `src/eternal_lurrus_v1.rs` (only their `spell_delayed_source` copies); new `tests/eternal/xcheck_hardening_v1.rs` | now; does not block training |
| **T** (addition) | X13 | `src/mana.rs` (`plan_activation_mana_v1`); new `tests/eternal/xcheck_autopay_v1.rs` | now, inside T; otherwise lane A after T merges and before P branches |
| **R1** (addition) | D8 (effect.rs part) | `src/effect.rs` 7480-7490 and 21290-21300 | if R1 is still open; otherwise H after R1 merges |
| **P** | X06 as in R2.6; X16 if the lead decides so | as in R2.6 | after T, R1, encfill and encode merge |
| **G** cast methods | X17, D7, D10 | `src/engine.rs` 14866-14905, 18450-18590, 19174-19182, 42280-42360 and 43684-43770; a test file of its own, or X8's | after T and P merge; it shares the announcement path and the decision surface with P |
| **X7** tests | TG-53, TG-56 | new `tests/eternal/xcheck_kaito_v1.rs` | now |
| **X8** tests | TG-54, TG-55, TG-57; ignored tests for X16 and X17 | new `tests/eternal/xcheck_q_copies_v1.rs` | now |
| **X9** tests | TG-58, TG-59, TG-61 | new `tests/eternal/xcheck_removal_zones_v1.rs` | now |
| **W** (addition) | TG-60 | `tests/eternal/xcheck_warp_v1.rs` | now; otherwise X9 after W merges |

- **Registration:** before lanes branch, the lead commits stub registrations for the six new test files in `tests/eternal_integration.rs`. Each file starts with `#![cfg(feature = "popular-202612-fixtures")]`, as in round 1.
- **Ignored tests:** lead ruling 5's convention applies. For an item with no fix lane yet, use for example `#[ignore = "xcheck X16: awaits the lane P decision"]`.
- **Files no round-2 lane touches:** trigger.rs, event.rs, eternal_pauper_pf2a_v1.rs, eternal_cube_c7c_v1.rs, rl.rs and popular_w14_v1.rs.
- **Soak:** soak may edit any file, so lanes C and H check soak's branch for overlapping hunks before they merge.

## R2.6 X06 design gate (the critic's recommendation; awaits the lead)

### Verdict

Graft the two designs. Neither can be implemented as written: in both, a decline in a window whose cost is not payable at that moment halts the game (defect A).

Both designs already share the rules model:
- The payer may activate mana abilities while the effect asks for the payment (CR 608.2g, 605.3a, 117.1d).
- Decline is always offered. Pay is offered only while the cost can be paid now (CR 118.3).
- One opt-in `RuntimeRulesV1` flag. No new `Action`, no new `ActionSemanticV1`, no FlatV9 change.

Take from Design 1 (engine-first):
- An appended `Decision::ChooseManaPaymentV1 { player, source, default, purpose, can_pay_now, mana_abilities }`. Admission then checks against what was issued, and exhaustive matches force every consumer to handle the variant or refuse it.
- Window activations go through `checkpoint=true` and the existing eternal pending-effect branch of `collect_and_queue_triggers` (engine.rs:23008-23026). Triggers are matched at the event (CR 603.2), deferred to `e7b.dredge_captures`, and put on the stack at the final checkpoint (CR 603.3).
- The `set_runtime_rules_v1` guards.
- One mana-action helper that takes the activator, including Tablet's direct call.

Take from Design 2 (contract-first):
- One `EpisodeRuntimeRulesV1` preset, set in the December template, so `check_standard_top10_episode_v1` enforces it for eval, web and training.
- A Rust FlatV9 window export plus a Python features_v12 parity test.
- Pins that the flag-off state serializes to the same bytes.
- Coverage of the Aberration Ward continuation.

### Defects to fix before implementation

- **A. A decline halts any window that is not payable now (both designs).**
  - The answered frames check payability before they look at the answer: effect.rs:15206-15215 (Ward) and 15300-15308 (tax).
  - So do the guard validators: `validate_counter_unless_pays_frame` (7858-7866) and `validate_counter_target_unless_pays_frame` (8124-8132).
  - Any failure becomes `halted = InvalidEffectContinuation` (engine.rs:24052-24070).
  - Repro: Theorix Charm mode 1 against a P1 who controls Gene Pollinator, one Forest and a vanilla creature. P1 declines.
  - Fix: under the flag, require payability only when the answer is "pay".
- **B. Every site that requires payability needs the relaxed mode.**
  - The staging re-validation at effect.rs:17617-17626 and 17772-17780.
  - The pending arms at effect.rs:13424-13433 and 13483-13491. They run at step entry (engine.rs:37992), at every drain and in the RL observation (rl.rs:7661).
  - Aberration Ward at effect.rs:11306-11315.
  - Kykar at kykar_v1.rs:423-431 (Cube only).
  - Fix: replace the bool with `PayabilityV1 { PayableNow, BindingOnly }`.
- **C. The reachability search will not work as specified.**
  - Design 1 prunes with `autopay_pairs_v1`, which is empty under eternal-fixtures (priority_action_windows_v1.rs:163-165).
  - Design 2's `search_v1` (priority_action_windows_v1.rs:331-370) needs a decision that has already been issued, so it can't run inside the staging arm.
  - Fix: a depth-first search on clones.
    - Fast path: `can_pay` already finds a plan.
    - Otherwise, branch only on the payer's non-automatic activations. Use one unrestricted color per (source card, cost target), grouping cost targets as `activations_v1` does (priority_action_windows_v1.rs:200-290).
    - Apply each step with `activate_mana_ability_for_with_checkpoint(clone, payer, .., false)` under `PreviewMeterV1::detached()`, and re-test `can_pay` after each.
    - This is exact for every December board. Keep "cap reached means open" as a safety net: over-approximating is safe because decline is always legal.
- **D. Design 1's P5 dead-end board can't be built.** It makes at most 2 mana against a tax of {3}. Use the repro in A, or Springleaf Drum, Llanowar Elves and a vanilla creature against {2}.
- **E. The soak is not covered by the template.** lane/soak plays through `LimitedJsonlServerV1` schema 5 (tests/eternal/standard_top10_soak_v1.rs:7 and 41), which has no way to set runtime rules. The web lane does go through the template.
- **F. Weaker points in Design 2.**
  - With `checkpoint=false`, window events sit in `event_log` across decisions. In non-eternal builds the same call runs `collect_and_process` mid-resolution (engine.rs:23028-23033).
  - Its activation cap deviates from the rules once it is reached. Replace the cap with a `set_runtime_rules_v1` refusal when any card in the game has a mana ability whose cost neither taps nor sacrifices (same pattern as `graveyard_order_readers_present`, engine.rs:506-514).
- **G. The `RuntimeRulesV1` doc must change.** engine.rs:430-434 says these options never change legal outcomes, and this flag does. Reword it as a rules-fidelity option that is a new runtime identity.
- **H. One preset name only.** `EpisodeRuntimeRulesV1` is a single enum (expanded_deck_training_v1.rs:1787-1813), and each name is a runtime identity. Mint one name now (open question 3).

### Plan

0. **Base:** the integration branch after T, R1, encfill and encode merge. encfill d5a74d1 touches rl.rs, rl_session.rs and expanded_deck_training_v1.rs.
1. **The flag.** Add `noncast_payment_window_v1` to `RuntimeRulesV1` (engine.rs:437-479):
   - with `#[serde(default, skip_serializing_if = "std::ops::Not::not")]`;
   - hash the token `b"noncast-payment-window/v1"` only when the flag is set;
   - add `const NONCAST_PAYMENT_WINDOW_V1` and the reworded doc (G).
2. **Validators.** Add `PayabilityV1` to `validate_counter_unless_pays_generic` (effect.rs:7644) and `validate_counter_target_unless_pays_binding` (8021), and apply it at every site in B.
3. **A new module, `src/mana_payment_window_v1.rs`,** with:
   - `enabled`;
   - `reachable` (the search in C);
   - `decision`;
   - `activator`: the payer, while the flag is on and a Ward or tax choice is pending.
4. **Staging** (effect.rs:17609 and 17759). Under the flag, open the window when the cost is reachable; otherwise counter at once, as today. With the flag off the code is unchanged.
5. **Presentation.** `drain_pending_effect_or_decide` (engine.rs:24093-24105) returns `ChooseManaPaymentV1` for the two generic-mana purposes. Ward that costs life keeps its current decision.
6. **Admission.** Add a `decision_offers_v1` arm before engine.rs:2132:
   - "decline" is always accepted;
   - "pay" only when `can_pay_now`;
   - a mana action only from `mana_abilities`, when `mana_action_offered_v1` holds.
7. **Step.**
   - In `step_without_linked_aura_v1`, guard before `match action` (around 38173): while a window is open, accept only the answer or mana actions.
   - Fold the four mana arms (38240-38282), including Tablet's path at 38259-38265, into `activate_mana_action_v1(state, activator, action, checkpoint)`.
   - Make `available_mana_abilities` (19441) `pub(crate)`.
8. **Answer precheck.** In `choose_resumable_boolean` (effect.rs:5628), refuse "pay" while `can_pay` is None, without consuming the choice (the pattern at 5697-5713).
9. **RL.**
   - Candidate rows, in this order: decline; pay, when payable now; then `for_each_mana_action` for each source in `mana_abilities`. The Ward source uses `stack_source_ref` under the public shroud.
   - Also update: the actor lists (rl.rs:9493-9504 and policy_surface_v5.rs:69-110); an rl_session.rs:3712 arm that reuses the priority mana-row walk (3099-3260); and the step_bound_v1.rs answerer (2351-2440).
   - Legacy bridges refuse the new variant explicitly.
10. **Session guard.** `set_runtime_rules_v1` (rl_session.rs:9484) refuses the flag unless both seats use engine-windows-v1, the build has eternal-fixtures, and the termination check in F passes.
11. **Profile.**
    - Add `EpisodeRuntimeRulesV1::NoncastPaymentWindowV1`, named "noncast-payment-window-v1".
    - Set it in the template (lane/train standard_eval_v1.rs:124 and python/tools/standard_top10_v1.py). Whichever of P and lane/train merges second makes that edit.
    - The soak needs its own way to set it (open question 4).
12. **Docs.** Update §2.5 and residual risks 4 and 9 in this file.

### Serialization, RL and encoder

- The only new persisted data are the flag and the preset name. An open window is already fully described by existing state: the pending choice, the pools, the mana-ability activation records and the deferred captures.
- Rows use existing kinds only: `ChooseEffectBoolean` (16) and `ActivateManaAbility` (3). FlatV9's width, vocabulary and digests don't change.
- Known gap: the {2} or {4} amount of We Say Thee Nay!'s tax is not a feature.

### Tests (tests/eternal/xcheck_payment_v1.rs and others)

Rules tests, with the flag on unless stated:
1. **No More Lies against a Swamp, two Treasures and Sackville.**
   - The menu has no "pay" row at first; "pay" appears after two Treasure activations.
   - During the window the captured triggers are deferred.
   - After No More Lies resolves, two Sackville drains go on the stack above the spell.
   - With the flag off, the spell is exiled with no decision.
2. **Springleaf Drum** tapping a creature its controller gained control of this turn.
3. **Ward {2} paid with Gene Pollinator.** Variant: Pollinator is summoning-sick, so the cost is unreachable and the spell is countered with no decision.
4. **Theorix Charm mode 1** ({2}).
5. **We Say Thee Nay!** at {2}, and at {4} with teamwork.
6. **An unreachable cost** is countered at once.
7. **The decline regressions from A:** declining at once, and declining after a dead-end activation.
8. **Mana floated before a decline** stays until the end of the step.
9. **Pool versus sources.**
10. **Activator routing,** including Tablet.
11. **Admission refusals.**
12. **Starting Town's pay-1-life ability at 1 life** inside the window.
13. **Uncounterable targets:** identical results with the flag on and off.
14. **Flag-off pins.**

Invariance tests:
- With the flag off, serialization and hash bytes are unchanged, and every suite and FlatV9 digest is unchanged.
- A lockstep differential: all 100 pairings × N seeds, with `ranked_v1` in both seats, flag on versus flag off.
- States outside a window encode to identical bytes.

Replay tests:
- A snapshot taken mid-window round-trips through JSON.
- Replaying the action log gives identical hashes.
- The reachability search leaves the real state unchanged.
- `FastActorSessionV1` rebuilt mid-window gives identical candidates.

RL and session tests:
- Candidate order and the session validator.
- `ranked_v1` and `ranked_v2` decline.
- Each guard refusal in `set_runtime_rules_v1`.
- The template carries the preset.
- The FlatV9 forced-state probe and the Python parity export.

Soak counters:
- windows opened;
- payments that used a non-automatic source;
- dead ends;
- declines after an activation;
- taxes countered with no decision while non-automatic sources were untapped.

### Cast payment (CR 601.2g-h): defer it

- Under engine-windows-v1, floating mana before the cast already gives the player control of sources and colors.
- The only rules-visible difference in these decks is where a Sackville drain from a Treasure spent on a cast goes: below the spell instead of above it.
- A cast window would need either a solver for full costs or the reversal machinery of CR 734.1. It would add decisions to every cast, need new probes and become a new runtime identity, at about two to three times P's size.
- Add a soak counter: a Treasure sacrificed while Sackville is on the battlefield, then a cast by the same player before the next pass.

### Frequency (estimate)

About 40 of the 100 ordered pairings contain both a tax deck and a payer deck with non-automatic sources. The outcome differs in under 1% of games.

### Round-2 inputs to P

- **X16** is a cast during resolution (CR 608.2g), where floating mana early is not equivalent. Covering it needs the cast-window machinery for colored pips (open question 11).
- **X13:** if T doesn't take it, P is the next lane to own mana.rs.
- **Generic mana from the pool** is paid in a fixed order (C, B, U, W, G, R; mana.rs:117-124). That is open question 6.

### Open questions for the lead

1. **Decision shape:** the new `ChooseManaPaymentV1` variant (recommended), or reuse `ChooseEffectBoolean` (less churn, but consumers can drift without any error).
2. **Reachability gate:** the pruned exact search (recommended); always open the window when a non-automatic source exists; or always ask, as XMage does. All three give the same outcomes and differ only in how many decline-only windows appear.
3. **December profile:** the window alone, or a composite preset that also turns on `loss_ends_game` (issue #433). Decide now: each preset is a runtime identity.
4. **Soak plumbing:** add a flag or schema option to `LimitedJsonlServerV1`, or move the soak to `expanded_episode_session_v1`.
5. **G1/G2:** accept before the freeze that `uniform_legal_v1` behaves differently at tax and Ward decisions.
6. **Leftover colors:** let mana floated before the window follow the fixed order (recommended), or add a "pay" row for each leftover multiset.
7. **Tax amount:** leave We Say Thee Nay!'s amount unobserved, or add it to the encfill extension.
8. **Termination:** the `set_runtime_rules_v1` refusal (recommended) or Design 2's cap.
9. **Cube:** turning the flag on for Cube later is a new Cube identity and a new genesis.
10. **Cast-payment window:** confirm the deferral.
11. **(Round 2) X16:** extend P to casts made during resolution (Q copies), or defer X16 with the cast-payment window and count it in soak.

## R2.7 Residual risk after both rounds

1. **Nothing was built or run in either round.** Unchanged from round 1.
2. **Cross-card coverage.** The six pairs that residual risk 2 named are now traced:
   - Q's grant against the field (R2-F1, R2-F2): correct, apart from Q2 and X16.
   - Exclusions of cast copies in cast-state notes (R2-F2): every cast, cast copies included, goes through the single finish path (engine.rs:43316-43340), and only copies made on the stack are excluded. That is correct under CR 707.12.
   - Kaito's ninjutsu identity (R2-F1, R2-F5): correct, apart from X14 and Q3. Tests: TG-53.
   - Thor, Tablet and Cori with Icetill Explorer (R2-F2): they can't meet in these decks. Icetill is in mono-green; the others are in 4c.
   - Deadly Cover-Up's name matching (a verifier spot check, plus the `object_name` default): TG-61.
   - Three Steps Ahead copying a Spider-Man copy (R2-F1): unreachable in these decks.

   Still not traced:
   - Q copies of dimir-reanimator cards, reachable only through Spider-Man copying Q: Deceit's evoke via `chandra_alt`, Overlord's impending, Emeritus's prepare, and Bitter Triumph's cost branch. These depend on Q2 and D3.
   - Last-known information for a Spider-Man copy that dies or leaves the battlefield (TG-03 territory).
   - How mana spent on Q copy casts is tracked.
   - Jeskai Revelation bouncing a warp-cast spell, a Spider-Man copy or an impending Overlord spell, beyond the generic path.
   - Sagas against Get Lost, Inevitable Defeat or Seam Rip while a chapter trigger is on the stack.
   - Lively Dirge returning cards held in linked exile.
   - Strategic Betrayal against a stunned creature.
   - Seasoned Cryomancer's reflexive trigger against hexproof or ward.
   - No More Lies and Three Steps Ahead against copies of spells on the stack.
3. **Systemic patterns: closed for the paths these decks reach.** R2-F3's sweep found:
   - token identity: three more reads of the definition's flag (D8), all unreachable;
   - ObjectId-only bindings: only X09's producers (effect.rs:26507, 26543, 26921);
   - counter writes: all go through Michelangelo's replacement, except D5;
   - name-keyed code and reads of current types: correct.

   Not swept:
   - about 297 reads of the definition's `is_token` in modules these decks don't reach;
   - Petrified Hamlet and other land-name matching (the definition's name versus `effective_name`).
4. **Payment model** (R2-F6, with the verifier's corrections).
   - Traced as correct:
     - the auto-payer uses only the primary abilities of automatic sources;
     - floating mana is spent first;
     - restricted mana works (Great Hall, Tablet, Cavern, Pit of Offerings);
     - noncast payments accept only Powerstone units;
     - cost assembly works (Momo, affinity, power-up, teamwork, harmonize, spree, kicker, bargain, blight, evidence, X, free casts);
     - the RL surface offers every color and cost-target mana action (rl.rs:16501-16585).
   - New: X13 and X16.
   - Limits of the model, accepted:
     - Generic mana from the pool is paid in the fixed order C, B, U, W, G, R (mana.rs:117-124), so a player controls colors only by floating exactly the cost.
     - The pay-1-life abilities of Starting Town and Great Hall are logged as `life_loss`, not `life_payment` (engine.rs:20984-20990). CR 119.4 makes paying life a loss of life, and nothing in these decks tells the two apart.
   - Not traced:
     - the wide-commit payment path `pay_spell_plan_wide_v59`;
     - solver backtracking for sources that yield more than one mana, and for Tablet's RR;
     - whether the legal-action list offers a cast that needs a non-automatic source before the player floats that mana.
5. **History-based checks.** Unchanged: Lane W must prove that `event_history` keeps the events it needs. X15's preferred fix also reads `event_history`, but only within one combat.
6. **XMage limits.**
   - Round 2 read these XMage classes: ninjutsu, Combat and the combat-step classes, CopyTokenFunction, TheNakedTime, ImpendingAbility, ThorGodOfThunder, TabletOfDiscovery, EarthbendTargetEffect, WarpAbility, SuperiorSpiderMan, ThreeStepsAhead, KaitoBaneOfNightmares, and the CounterUnlessPays family.
   - It did not read: Cori, Icetill, Uldaros, Emeritus, Cultivator, Momo, Sage, Mistrise, Great Hall, the harmonize cards, Starting Town, Drum, Pollinator, Fountainport, Sapling Nursery, the Verges and Deceit.
   - Process note: `/home/user/magefree/mage` is a blobless partial clone. The verifiers' `git show` reads fetched blobs into it, and an aborted `git grep` started an auto-pack. Refs and the working tree are unchanged. Later rounds should run git there with `-c gc.auto=0` and avoid `git grep` over HEAD.
7. **Lanes w16 and w16b have merged** (e749812 and a34e68a). After T merges, re-check X01 for Uldaros copies, and TG-07.
8. **Combat.** R2-F5 reviewed the whole Foundations path and found it correct apart from X14 and X15. It covered:
   - damage division, trample, deathtouch, and the first-strike and double-strike damage waves;
   - blocking legality, including menace and maximum-blocker limits;
   - attack legality;
   - attack and combat-damage triggers;
   - vehicles and animated lands.

   Not traced:
   - CR 506.4's removal from combat when a permanent stops being a creature. No generic implementation was found, and no December case during combat was found either.
   - Legacy combat (D6, refined in R2.2).
9. **Frequencies are still estimates from deck counts.** Add the counters in R2.8.
10. **Encoder.** Round 2 changes it only in two places:
    - X14's fix changes `combat.attackers` in one rare state.
    - X15's fix adds decision points in two combat steps.

    Making the Q grant visible is task #11. The ninjutsu reveal (702.49b) was not checked.
11. **New: Q1, Q2 and Q3 need sources outside this checkout,** either a judge or Gatherer and the printed card. Settle Q2 before training.

## R2.8 Soak counters to add (lead ruling 9)

Add these to the list in residual risk 9:
- an activation auto-paid by tapping its own source (X13);
- a ninjutsu resolving after its inherited planeswalker left, split into "left before the activation" (Q3) and "left after it" (X14);
- combats where every declared attacker left before blockers were declared (X15);
- Q copies that ceased with no offer while the activator had untapped non-automatic sources (X16);
- every Q copy cast, to measure how much Q2 matters;
- graveyard casts where both a permission and flashback applied (X17);
- aborted casts of cards that had a cast permission (D10);
- the critic's counter: a Treasure sacrificed while Sackville is on the battlefield, followed by a cast by the same player before the next pass.

## Appendix R2-A: Merged, duplicate and dropped items

| Item | Disposition | Reason |
|---|---|---|
| R2-F2-01 | merged into Q2 | same question as R2-F1-01 |
| R2-F5-02 | merged into X14 | same defect as R2-F1-02 |
| R2-F2-M2 | merged into D7 | same hand-only check as R2-F2-02 |
| R2-F2-M1 | merged into X17 as its latent twin | same precedence root cause |
| R2-F5-03 | DUPLICATE of D6 | Its London branch is the HarnessV2 London session that D6 already names. Its reachability claim was wrong: mixed seats are refused, not demoted to legacy combat. The configured trainer (lane/train standard_eval_v1.rs:128-131 → expanded_deck_training_v1.rs:3944) and the soak (`new_with_public_shroud_v1`) both use Foundations combat. D6's wording is refined in R2.2 |
| R2-F1-03, in part | dropped | Entry with 4 loyalty and creature status are already tested (`tests/standard/standard_magezero_family_ef_v1.rs:17-36` and 63-78; `src/flat_v9_live_guard_tests.rs:124-128`). The path where Kaito attacks a player is TG-26 |
| R2-F1-04(b) | dropped | Covered at HEAD by `tests/eternal/popular_w16_v1.rs:2280` (from 7611b22, merged at a34e68a) and :1565 |
| R2-F1-04(c) | dropped | Unreachable: Three Steps Ahead is only in dimir-control and copies only "you control"; Spider-Man is only in dimir-reanimator; no deck changes control |
| The "natural line" in R2-F1-02 (planeswalker killed before the activation) | moved to Q3 | A different rules case (506.4c) |
| R2-F4-01, in part | narrowed to TG-58 | The general ordering (exile after a replacement still returns an earthbent land) is already tested at `tests/eternal/eternal_cube_c9a_v1.rs:1188-1201`. The Enduring trigger reads the committed event (trigger.rs:7757-7764), so no hook order is at risk |
| R2-F4-02, the exile half | narrowed to TG-59 | Covered generically by `tests/eternal/eternal_vintage_e7b_v1.rs:1378-1393` |
| R2-V1-M1 (i) and (ii) | already covered | R2-F2 traced how cast copies are counted under CR 707.12, and found that Thor, Tablet and Cori can't meet Icetill in these decks |
| R2-F6's checked-correct summary | PLAUSIBLE, no finding of its own | The items its verifier found became X13 and X16. Its corrections are in R2.7 item 4 |
| Refuted | none | — |

## Appendix R2-B: Corrections that matter to test writers

**Paths**
- `resolution_cast_v1` lives at `src/resolution_cast_v1.rs`, mounted by `#[path]` at engine.rs:74-75. It is not under `src/engine/`.
- The recipes for Soulstone Sanctuary and the Restless lands are in `/home/user/mtg-kernel_experiments/build_support/standard_lands_v1.rs`, at the repository root, not under `mtg-kernel/`.
- `popular_w16_v1.rs` and its tests have different line numbers at c11d202 and a34e68a. Every other file cited is identical at both commits.

**Rules**
- Reversing an illegal action is CR 734.1-734.2. CR 726 is the monarch.
- Ninjutsu is 702.49. Rule 508.4a is at cr_20261106.txt:2320.

**Costs and setup**
- Bitter Triumph needs its additional cost. Give the caster a spare card, or at least 3 life to pay.
- Bitter Triumph plus two ninjutsu activations costs 8 mana.
- Q's ETB shuffles the library first. Build the library as N lands plus exactly one nonland card, as `q_grants` does.
- After a ninjutsu activation, priority returns to the activator (engine.rs:44153-44154).

**Card facts**
- Great Hall's {5} animation has no duration.
- Three Steps Ahead is an instant, so it triggers an animated Great Hall.
- Deck counts: Restless Reef is dm 2, dc 1, dr 4. Great Hall is 4c 4, dc 1.
- Sear has no printed flashback.
- "Jace tokens" means the Jace planeswalker tokens created by empower.
- TG-02c and TG-12b are planned tests, not existing ones.
- Masked Vandal and Ruin-Lurker Bat are not December cards.

## Appendix R2-C: ID crosswalk

- X13 = R2-F6 verifier item M1
- X14 = R2-F1-02, R2-F5-02
- X15 = R2-F5-01
- X16 = R2-F6 verifier item M2
- X17 = R2-F2-03, R2-F2-M1
- D7 = R2-F2-02, R2-F2-M2
- D8 = R2-F3-02
- D9 = R2-F3-03
- D10 = R2-F2-04
- D6 refinement = R2-F5-03
- Q2 = R2-F1-01, R2-F2-01
- Q3 = R2-F1-02 verifier correction (2), R2-F5-02 verifier note
- TG-53 = R2-F1-03
- TG-54 = R2-F1-05
- TG-55 = R2-F1-04(a)
- TG-56 = R2-F1-06
- TG-57 = R2-F3-01
- TG-58 = R2-F4-01
- TG-59 = R2-F4-02
- TG-60 = R2-F4-M1
- TG-61 = R2-V1-M1(iii)
