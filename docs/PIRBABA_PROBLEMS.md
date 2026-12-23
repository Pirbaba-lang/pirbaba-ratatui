# Pirbaba problems found while building pirbaba-ratatui

Dogfooding protocol: every problem hit while writing
this package against released Pirbaba is recorded here
with a minimal repro and sent to the Pirbaba creator
chat. Entries are numbered RT1, RT2, ... in the order
found. Each entry states the Pirbaba version, what was
expected, what happened (CI run / error output), the
minimal repro, and the workaround used in this repo
(if any). Problems are only recorded with evidence;
guesses and upstream ratatui divergences belong in
docs/PARITY.md, not here.

Status values: open (no fix yet), fixed in X.Y.Z
(verified in CI on that release), workaround (shipped
code avoids the shape; removal deferred until the fix
is verified).

## Open

### RT1: later-defined method not callable (SY2 recurrence)

- Version: Pirbaba 0.13.1 (released).
- Severity: medium (positioned diagnostic, no
  miscompilation seen, but the ordering constraint is
  undocumented and keeps biting fresh copies).
- Status: workaround (impl blocks hoisted; removal
  deferred until the fix is verified in CI).
- Evidence: CI run 51139135946, both jobs red, on
  commit 7b3889a. Compile error at
  `vendor/ratatui/src/lib.prr:1814:34` on
  `dhoro z: songkhya = blk.borders((15));` inside the
  free fn `rat_block_bordered`, reported as a
  trait/impl/method error. In `src/lib.prr` the call
  sat at line 1814 while `bastobayon Block` was defined
  at line 2020, after the caller. The same hazard
  applied to `Paragraph`, `Terminal` and `Frame`, whose
  impl blocks also sat after the widget free fns that
  call their methods.
- Expected: method resolution is order-independent
  within a file, as free-fn resolution already is (the
  methods themselves call `rtw_*`/`rat_*` free fns
  defined later without error). Actual: a method is
  only callable after its `bastobayon` block.
- Minimal repro (the shape that failed):

  ```pirbaba
  kathamo Block { gopon st: songkhya }

  kaj rat_block_bordered() -> Block {
    dhoro bodlano blk: Block = rat_block_new();
    dhoro z: songkhya = blk.borders(RAT_BORDER_ALL);
    ferot blk;
  }

  bastobayon Block {
    kaj borders(&ami, bits: songkhya) -> songkhya {
      ferot rtw_wset(ami.st, 0, bits);
    }
  }
  ```

- Workaround in tree: the four widget `bastobayon`
  blocks (Block, Paragraph, Terminal, Frame) are
  hoisted to immediately after the four `kathamo`
  declarations in `src/lib.prr`, with a comment citing
  this ordering constraint. A full audit of `src/lib.prr`
  plus the examples/tests/tools `.prr` files found no
  other call site ahead of its impl block.
- Note: this is the same root as pirbaba-syn SY2
  (later-defined impl method not callable, first hit
  inside one `bastobayon` block on 0.13.0). It is
  re-filed here because it bit a fresh copy again on
  0.13.1, this time across a free fn and a later impl
  block.
- Ask: fix method resolution to be order-independent
  within a file; failing that, document the ordering
  rule in LANGUAGE.md so copy authors can lay out impl
  blocks correctly the first time.
- Progress: CI run 51139748752 got past the RT1 site
  and failed later on a use-of-moved-value in our own
  code (`rtw_paragraph_render`), evidence the hoist
  worked; that bug is ours, not a compiler problem,
  so it gets no RT entry.

### RT2: no grapheme-cluster / display-width std API

- Version: Pirbaba 0.13.1 (released).
- Severity: medium.
- Status: workaround (hand-rolled subset in tree).
- Evidence: LANGUAGE.md's unicode section states there
  are no grapheme clusters, and no std display-width
  API is offered. ratatui needs both per cell: upstream
  segments text into grapheme clusters
  (unicode-segmentation) and measures each cluster with
  unicode-width before placing it in the buffer.
- Expected: a std grapheme iterator and a char/cluster
  display-width function. Actual: neither exists, so
  every terminal-UI package must hand-roll the tables.
- Workaround in tree: `rat_char_width` in `src/lib.prr`
  carries a hand-rolled subset table (common
  combining/zero-width ranges read as width 0, main
  East Asian wide blocks as width 2, rarer ranges as
  width 1), and paragraph reflow records one entry per
  codepoint, with width-0 combining marks riding along
  with the preceding codepoint at render. ZWJ and emoji
  sequences are not clustered; that divergence is
  documented in `src/lib.prr` and docs/PARITY.md.
  ASCII and wide CJK are exact.
- Ask: std grapheme-cluster iterator plus char display
  width (unicode-width tables), with trilingual names,
  so the subset table and the ZWJ divergence can be
  deleted.

### RT3: no raw-mode / termios / key-input std API

- Version: Pirbaba 0.13.1 (released).
- Severity: high for Step 2 (the crossterm-equivalent
  backend); Step 1 is unaffected because it ships only
  the test backend and the ANSI diff emitter.
- Status: open (no workaround in tree).
- Evidence: LANGUAGE.md's Terminal section offers only
  `is_terminal` / `terminal_width` / `terminal_height`.
  There is no tcgetattr/tcsetattr raw mode and no key
  event reading, so a real interactive terminal backend
  cannot be written against std: the program cannot
  take over the terminal, restore it on exit, or read
  keys and escape sequences as events. docs/PARITY.md
  records the crossterm backend + events as missing.
- Expected: std terminal raw-mode enter/restore plus a
  stdin key/escape-sequence event reader. Actual:
  neither exists, and no documented FFI path to libc
  termios is given.
- Ask: std raw mode (enter/restore, trilingual names)
  and a stdin key/escape-sequence event reader; or,
  failing that, a documented FFI path to libc termios
  (`tcgetattr`/`tcsetattr` struct layout and constants)
  that a backend can rely on.

### Inherited, not re-filed

- CL1 (from pirbaba-clap): no type aliases, so type
  names stay English-only; the 1:1:1 law is carried by
  free-fn aliases (37 English / 37 Banglish / 37
  Bangla).

### RT4: 12 argument-word cap blocks many-string APIs;
error location does not map to source

- Version: Pirbaba 0.13.1 (released).
- Severity: medium.
- Status: workaround (per-glyph setter shipped).
- Evidence: CI run 51226827044, both jobs red. The
  Sparkline custom bar set was first written upstream-
  shaped, one call taking the nine glyph strings:
  `bar_set_custom(empty, one_eighth, ..., full)`, each
  `&lekha`. Compile error: "too many parameters: at
  most 12 argument words (fat types like &str, slice,
  dyn count as 2)" — nine `&lekha` parameters are 18
  argument words. The reported location was
  `vendor/ratatui/src/lib.prr:54:13595`, which is not a
  real source position (the file's line 54 is a
  comment; the offending signature sat near line
  2025), so the error gave no usable pointer to the
  function at fault.
- Expected: either a higher argument-word cap, or a
  documented, ergonomic pack pattern for many-string
  APIs (a struct of &lekha fields still needs a
  constructor with the same arity); and diagnostics
  that name the function and its real source line.
- Minimal repro (the shape that failed):

  ```pirbaba
  kaj set_glyphs(a: &lekha, b: &lekha, c: &lekha,
      d: &lekha, e: &lekha, f: &lekha, g: &lekha,
      h: &lekha, i: &lekha) -> songkhya { ferot 1; }
  ```

- Workaround in tree: `bar_set_custom_glyph(level,
  glyph)` sets one of the nine glyphs per call (the
  preset sets write their glyphs directly).
- Ask: raise or document the argument-word cap with
  the recommended pattern for symbol-set-style APIs,
  and map the diagnostic to the real function/line.

### RT5: inline doshomik64 cast-times-call miscompiles

- Version: Pirbaba 0.13.1 (released).
- Severity: high (silent miscompilation, no diagnostic).
- Status: workaround (bind locals first).
- Evidence: CI run 51227158673. LineGauge filled width
  was computed inline as
  `rtg_floor(rupantor::<doshomik64>(span_w) * rtg_ratio_of(st))`
  and produced floor(ratio) instead of
  floor(span_w * ratio): ratio 1.0 over span 5 filled 1
  cell, ratio 0.5 over span 9 and ratio 0.4 over span
  19 filled none, while the label (computed from the
  same stored ratio) read correctly. Binding the same
  computation to locals first, exactly as the Gauge
  render already did, fixed it: CI run 51227470234
  differential scenes exact 39/39 including both
  LineGauge scenes.
- Expected: the inline expression and the bound-local
  form compute the same product.
- Minimal repro (the shape that failed; span_w a
  songkhya local, ratio_of a fn returning doshomik64):

  ```pirbaba
  dhoro filled_w: songkhya = rtg_floor(
    rupantor::<doshomik64>(span_w) * rtg_ratio_of(st));
  // span_w = 9, ratio = 0.5: filled_w was 0, not 4
  ```

- Workaround in tree: bind `ratio` and `filled` to
  doshomik64 locals before the cast back to songkhya,
  in rtg_line_gauge_render.
- Ask: fix the doshomik64 expression codegen (cast of a
  songkhya local times a doshomik64 call result, nested
  in a call argument), or document the restriction.

### RT6: no sin/cos (trig) in std

- Version: Pirbaba 0.13.1 (released).
- Severity: medium.
- Status: workaround (Taylor series in tree).
- Evidence: no sin/cos anywhere in the std surface
  this package can import; the language docs list
  pow/exp/log/sin/cos as missing math surface
  (GAP77). Canvas Circle needs sin/cos per degree
  step (upstream: radius.mul_add(angle.cos(), x)
  for 360 angles), so Step 4 hand-rolls
  rcv_sin_deg/rcv_cos_deg: quadrant reduction to
  [0, 90] degrees, Taylor through x^19/x^18,
  absolute error under 1e-12.
- Expected: std doshomik64 math (sin, cos, and the
  wider pow/exp/log/sqrt surface) with trilingual
  names. Actual: none; every geometry consumer
  hand-rolls approximations whose last-ulp behaviour
  differs from a libm, so a point exactly on a
  rounding boundary can land one dot off upstream.
- Workaround in tree: Taylor trig in rcv_sin_deg /
  rcv_cos_deg (src/lib.prr); circle scenes/cases use
  values robust at that error.
- Ask: std trig (sin/cos at minimum) for
  doshomik64, trilingual, so the Taylor code and
  its boundary risk can be deleted.

### RT7: mutable globals unsupported in prebuilt packages

- Version: Pirbaba 0.13.1 (released).
- Severity: medium (blocks prebuilt shipping of any
  library with process-global state).
- Status: workaround (source package only).
- Evidence: Step 5 raw mode must remember the saved
  termios between rat_raw_mode_enable and
  rat_raw_mode_disable, i.e. process-global state.
  The only surface is `sthayi bodlano` static mut
  (rtb_raw_saved / rtb_raw_work / rtb_raw_enabled in
  src/lib.prr, onirapod accessors), and LANGUAGE.md
  states static mut is not supported in prebuilt
  packages. This package therefore cannot ship
  prebuilt without losing raw-mode restore.
- Expected: static mut works in prebuilt packages,
  or a std raw-mode that owns the saved state (RT3).
- Ask: support `sthayi bodlano` in prebuilt
  packages, or land the RT3 std terminal surface.

### RT8: extern symbol names pollute the global namespace

- Version: Pirbaba 0.13.1 (released).
- Severity: medium (two FFI libraries cannot be
  consumed together).
- Status: open (no workaround in tree).
- Evidence: `bahir "C"` declarations take the real
  glibc symbol as the Pirbaba name, with no aliasing
  or module scoping. Step 5 declares tcgetattr,
  tcsetattr, cfmakeraw, ioctl, write, read, poll,
  malloc, free and c_int in src/lib.prr;
  pirbaba-libc declares the same names. A consumer
  importing both packages gets colliding
  declarations (same shape as pirbaba-libc LC10).
  The registry has no libc package, so Step 5 could
  not depend on pirbaba-libc and ships its own
  bindings instead (see docs/PARITY.md).
- Expected: extern alias syntax (local name differs
  from symbol) or module-scoped externs.
- Ask: `bahir "C"` aliasing / scoping so libraries
  can bind libc without owning the global names.

### RT9: path-dependency fetch walks unrelated tree dirs

- Version: Pirbaba 0.13.1 (released).
- Severity: medium (build order workaround in CI).
- Status: workaround (interactive example builds
  before any cargo target exists in the tree).
- Evidence: CI run 51258681355, differential job:
  `pirbaba fetch` for examples/interactive (path
  dependency on the repo root) failed with "cannot
  read dependency files: ratatui (cannot open
  directory at ../../../../tools/oracle/target/
  release/build/thiserror-impl/.../pty-harness)".
  Fetch walks the whole dependency tree, including
  unrelated cargo target/ fingerprint dirs, and a
  dangling entry fails the fetch. The same fetch
  succeeds in a clean tree.
- Expected: fetch copies the package's own files
  (entry + declared sources), or skips target/ and
  other build-output dirs, or tolerates unreadable
  unrelated entries.
- Ask: scope path-dependency fetch to package files
  / honour ignore rules for build output.

### RT10: const/fn name collision reported as generic const error

- Version: Pirbaba 0.13.1 (released).
- Severity: low (positioned error, but the message
  names neither the collision nor the other
  declaration; same diagnostic family as RT4).
- Status: workaround (constants renamed).
- Evidence: CI run 51261221283, both jobs red.
  `sthir rat_logo_khudro: songkhya = 0;` (line 416)
  and the alias `kaj rat_logo_khudro() -> RatatuiLogo`
  (line 14380) share one name. The compiler reported
  `error at lib.prr:14380:5: const error: non-const
  expression, type mismatch, overflow or duplicate
  const` — pointing at the function, calling it a
  const error, and never mentioning the constant at
  line 416 that it collides with.
- Expected: a duplicate-definition diagnostic naming
  both declarations and their lines (const at 416,
  fn at 14380), as other duplicate-name errors do.
- Minimal repro (the shape that failed):

  ```pirbaba
  sthir rat_logo_khudro: songkhya = 0;
  kaj rat_logo_khudro() -> songkhya { ferot 0; }
  ```

- Workaround in tree: the size constants are named
  `rat_logo_akar_khudro` / `rat_logo_akar_chhoto`
  (and Bangla equivalents), leaving the short names
  to the alias functions.
- Ask: name both colliding declarations in the
  diagnostic; failing that, reserve the "const error"
  wording for actual const-expression failures.

### RT11: cross-module forward references unresolved

- Version: Pirbaba 0.13.1 (released).
- Severity: medium (module-split tax; every library
  that outgrows one file pays it, and the workaround
  is 159 hand-maintained declaration lines here).
- Status: workaround (ghoshona decls + alias moved).
- Evidence: Step 10 module split. Within one file,
  free-fn forward references and type-alias forward
  references resolve order-independently. Across
  spliced modules they do not: CI 51277241163 red,
  `error at vendor/ratatui/src/ratatui/widgets.prr:94:26
  unknown name` on `rtg_set_percent(...)` defined in
  the later gauge module; CI 51277589239 red,
  `backend.prr:84:21 type mismatch` on `c_int`, whose
  `prokashyo prokar` alias sat in the later events
  module. The widget impls (hoisted for RT1) call 159
  body helpers in later modules, each now bridged by
  a `ghoshona` declaration at the top of widgets.prr
  (the pirbaba-clap precedent, at 10x the count); the
  c_int alias moved to backend.prr, the first FFI
  module in splice order. Related split tax, already
  filed by clap as CL53: `gopon` fields are
  file-private with no pub(crate) form, so all 51
  handle `st` fields lost `gopon` in the split
  (CI 51277021561).
- Expected: name resolution across a package's
  spliced modules is order-independent, as it is
  within one file; or the ordering rule (decls for
  forward free fns, aliases before first use,
  file-private fields) is documented in LANGUAGE.md
  so split authors lay modules out correctly first
  time.
- Minimal repro (the shape that failed):

  ```pirbaba
  // src/lib.prr
  byabohar pkg::a;
  byabohar pkg::b;
  // src/pkg/a.prr
  kaj caller() -> songkhya { ferot helper(); }
  // src/pkg/b.prr
  kaj helper() -> songkhya { ferot 1; }
  // error: unknown name helper (in a.prr)
  ```

- Workaround in tree: 159 `ghoshona` declarations in
  src/ratatui/widgets.prr, c_int alias in
  src/ratatui/backend.prr, `gopon` dropped from
  handle fields.
- Ask: order-independent cross-module resolution for
  free fns and type aliases; failing that, document
  the module ordering rules in LANGUAGE.md. A
  pub(crate)-style field visibility (CL53) would let
  split libraries keep handle internals private.


### RT12: std JSON has no builder API; exact-format
writers must hand-roll

- Version: Pirbaba 0.13.1 (released).
- Severity: medium-low (workaround shipped; every
  library emitting exact JSON shapes pays it).
- Status: workaround (own writer + parser in tree).
- Evidence: Step 11 serde support. std JSON
  (std/json.prr, in `byabohar std`) is a DOM:
  json_parse/json_get/json_at/json_as_* and
  json_stringify of a parsed DOM, with duplicate
  keys first-match and no builder API (LANGUAGE.md
  states this). Emitting an exact external shape
  (serde field order, skip-none/empty fields,
  externally-tagged enums) cannot be built with it,
  and importing all of std breaks this library's
  lean-import method-cap budget (alloc/string only).
  Step 11 therefore hand-rolls a writer + strict
  recursive-descent parser (~1,500 lines of
  src/ratatui/serde.prr) with serde_json escaping,
  depth cap, duplicate-known-field rejection and
  trailing-garbage checks.
- Expected: a std JSON builder (object/array/string/
  number/bool/null constructors + stringify) usable
  without importing the whole std surface, or a
  documented lean json module import.
- Workaround in tree: rtsd_* writer/parser in
  src/ratatui/serde.prr.
- Ask: std JSON builder API (trilingual), ideally
  importable as its own module so lean libraries do
  not pay the full std method surface.

### RT13: macro arms select by argument count only;
no repetition, token patterns or variadic

- Version: Pirbaba 0.13.1 (released).
- Severity: medium (macros exist and work, hygiene
  included; the shape limits force API divergence
  from upstream macro crates).
- Status: workaround (constructor-backed macros
  shipped in Step 12).
- Evidence: LANGUAGE.md section 8b — invocation
  selects an arm by argument count, at most 4
  params/args, fragment specifiers accepted and
  ignored, no repetition syntax. Copying
  ratatui-macros 0.7.2 hit every limit: upstream
  `constraints![==5, ==30%, >=3, <=1, ==1/2, *=1]`
  needs token-pattern arms (==, %, >=, <=, *=) and
  6 elements; `line![x; 3]` / `text![x; n]` /
  `row![x; n]` need the `value; count` form;
  `line!["a", span, "b".bold()]` needs per-element
  Into conversion; `span!("{:04}", n)` needs format
  machinery. Step 12 therefore ships real macros
  (42 = 14 x English/Banglish/Bangla) whose arms
  expand to builder free fns, capped at 4 elements,
  with *_text! forms for string elements,
  *_repeat! forms for repetition, constraint
  constructor fns for the token forms, and
  rat_layout_add_constraint /
  rat_table_add_width_constraint for lists past 4.
- Expected: macro_rules-style repetition
  ($( ... ),* / $( ... );*), token/literal pattern
  arms, and more than 4 arguments, so a macro crate
  can be copied with its surface intact.
- Minimal repro (shapes that cannot be written):

  ```pirbaba
  macro constraints {
    (== $n) => { rat_constraint_length($n) };
    (>= $n) => { rat_constraint_min($n) }
  }
  // both arms have 2 params: selection by count
  // cannot tell == from >=, and 5+ elements or a
  // repetition form cannot be expressed at all.
  ```

- Workaround in tree: src/ratatui/macros.prr
  (builder-backed macros + format helpers);
  divergence documented in docs/PARITY.md.
- Ask: repetition syntax and token-pattern arms
  (or at least literal-token discrimination between
  same-arity arms) and a higher argument cap,
  trilingual, so macro-heavy upstream surfaces copy
  1:1.

### RT14: returning a droppable handle built from a
borrow of a local copy trips drop-check

- Version: Pirbaba 0.13.1 (released).
- Severity: low-medium (positioned diagnostic, no
  miscompilation; the rejected shape is the natural
  method-delegates-to-free-fn form, and the error
  does not suggest the bind-first workaround).
- Status: workaround (bind the result to a local,
  then return the local).
- Evidence: CI run 51290074412, both jobs red, on
  commit f524de0 (Step 13 first push). Compile error
  at `vendor/ratatui/src/ratatui/termion.prr:89:30`
  on `ferot rat_termion_size(&b);` inside
  `bastobayon TermionBackend { kaj size(&ami) -> Size }`,
  where `b` is a local handle copy
  (`TermionBackend { st: ami.st }`) and
  `rat_termion_size(&TermionBackend) -> Size` stores
  no borrow (Size is a word-buffer handle). Message:
  "drop-check error: borrow stored in a droppable
  value may outlive its referent". The sibling
  methods draw/clear with the identical shape but a
  songkhya return compile fine; only the droppable
  return type trips it.
- Expected: the return value carries no borrow, so
  the direct return compiles; or the diagnostic
  names the bind-first workaround. Actual: rejected,
  while `dhoro s: Size = rat_termion_size(&b);
  ferot s;` compiles.
- Minimal repro (the shape that failed):

  ```pirbaba
  kathamo TermionBackend { st: songkhya }
  // rat_termion_size(&TermionBackend) -> Size
  bastobayon TermionBackend {
    kaj size(&ami) -> Size {
      dhoro b: TermionBackend =
        TermionBackend { st: ami.st };
      ferot rat_termion_size(&b); // drop-check error
    }
  }
  ```

- Workaround in tree: bind-then-return in
  TermionBackend::size (src/ratatui/termion.prr),
  comment citing RT14.
- Ask: drop-check should not treat a droppable
  return value as storing the argument borrow when
  the callee signature carries no lifetime tie; or
  suggest the bind-first form in the diagnostic.

## Step 2 note

Step 2 (List/Table/Tabs/Scrollbar, package 0.2.0)
found no new Pirbaba problems. RT1 bit once more in
our own integration (CI 51218943591): the new Frame
render helpers called List/Table/Tabs/Scrollbar
methods whose bastobayon blocks sit after Frame.
Fixed by calling the rat_* free functions instead
(free-fn forward references are order-independent);
the ten new widget impls themselves follow the
hoisted-impl workaround and held. RT2's width subset and RT3's missing
raw-mode/key std remain as recorded above. Inherited
CL1 (no type aliases) forced the table cell type to be
named TableCell instead of upstream Cell.

## Step 3 note

Step 3 (Gauge/LineGauge/Sparkline/BarChart, package
0.3.0) found two new problems, RT4 and RT5 above. RT1's hoisted
impls and Frame free-fn helpers held for the seven new
widget types; RT2 covers the BarChart horizontal value
split (per-codepoint, not per grapheme cluster); RT3
still blocks the interactive backend. The doshomik64
ratio surface Gauge needs worked as LANGUAGE.md
documents (literals, cast, f64_bits storage).

## Step 4 note

Step 4 (Chart/Canvas, package 0.4.0) found one new
problem, RT6 above. RT1's hoisted impls and Frame
free-fn helpers held for the ten new types; RT5
discipline (bind every doshomik64 intermediate) was
applied throughout the f64-heavy chart/canvas code;
RT2 covers canvas label width; RT3 still blocks the
interactive backend. The world-map data embedding
(159 packed string literals, 400 bytes each) is
recorded here as a watch item: it compiled in CI,
but literal-length and module-size limits are
undocumented (CL52 family).

## Step 5 note

Step 5 (interactive backend, package 0.5.0) found
three new problems, RT7, RT8 and RT9 above. RT3 is worked
around, not fixed: the backend binds termios/ioctl/
poll directly over libc FFI (the pirbaba-libc proven
shapes), because the registry has no libc package to
depend on. RT1's hoisted impls held for the four new
types; RT2 covers per-codepoint key chars (no
grapheme/text events). Resize has no SIGWINCH
surface: autoresize re-checks the ioctl size on
poll timeout (documented in docs/PARITY.md).

## Step 6 note

Step 6 (Fill/RatatuiLogo/RatatuiMascot/calendar
Monthly, package 0.6.0) found one new Pirbaba
problem, RT10 above (const/fn collision diagnostic,
CI 51261221283). RT1's hoisted impls held for the five new
types; RT2 covers logo/mascot glyph width (all
width-1 art, exact). Calendar `today` extends RT8's
extern surface with libc `time` / `localtime_r` /
`gmtime_r` bindings in src/lib.prr (same global
namespace cost as the Step 5 termios bindings).
Date math is hand-rolled proleptic Gregorian
(days-from-civil); no std date/time surface was
needed beyond the libc clock. lib.prr is now about
627KB; the CL52-family module-size watch item from
Step 4 stands.

## Step 8 note

Step 8 (interactive hardening, package 0.8.0) found
no new Pirbaba problem. The SIGWINCH handler is a
plain `onirapod kaj` installed via `fn_addr` +
sigaction (152-byte struct, zeroed mask/flags,
glibc restorer), the pirbaba-libc Step 4 shape
applied directly instead of through its trampoline:
the handler only write()s one byte to a self-pipe,
so no closure environment crosses to glibc (LC5
stands for fat fns). It relies on fn_addr of a plain
fn being a stable C-callable address with the
songkhya argument in the first integer register --
proven by the cases raise-self check and the pty
resize phase in CI, but undocumented as an ABI
guarantee; a documented std signal-handler surface
would retire this workaround (RT3 family). NO_COLOR
reads getenv over FFI rather than std env (the
backend is FFI-shaped already; std env overlay
semantics are not needed here). RT7 still blocks
prebuilt shipping (winch pipe/handler globals join
the raw-mode globals); RT8's extern surface grows
(sigaction/pipe2/open/close/getenv/raise/
__errno_location). lib.prr is now about 705KB; the
CL52-family module-size watch item stands.

## Step 9 note

Step 9 (parity hardening, package 0.9.0) found no
new Pirbaba problem while splicing; nothing was
compiled locally (CI is the judge), so this records
integration only. The slice shapes again follow the
existing workarounds: Block custom border set and
BarChart custom bar set are one glyph per call
(RT4 pattern, the Sparkline precedent), new methods
land inside the existing hoisted bastobayon blocks
(RT1), and SparklineBar's kathamo precedes
bastobayon Sparkline. lib.prr grows past 800KB;
the CL52-family module-size watch item stands.

## Step 10 note

Step 10 (structural, package 0.10.0) split lib.prr
into src/ratatui/*.prr modules and widened widget
style storage to a packed add/sub/underline word.
The split surfaced RT11 above (cross-module forward
references) and the CL53 gopon tax; both worked
around in tree. RT1-RT10 unchanged.

## Step 11 note

Step 11 (serde support, package 0.11.0) added
src/ratatui/serde.prr (exact upstream JSON shapes)
and Cell diff_option/skip storage. It surfaced RT12
above (std JSON builder gap). RT1-RT11 unchanged,
workarounds held; serde module splices after
calendar, before aliases, so no new ghoshona decls
were needed (RT11 ordering respected by layout).

## Fixed

No problems recorded yet.

## Workarounds in tree

- RT1: widget `bastobayon` blocks hoisted directly
  after their `kathamo` declarations in
  `src/ratatui/widgets.prr` (spliced by `src/lib.prr`).
- RT2: hand-rolled combining/wide width subset table
  in `rat_char_width`; ZWJ/emoji sequences not
  clustered (documented divergence).
- RT4: `Sparkline.bar_set_custom_glyph(level, glyph)`
  one glyph per call instead of upstream's one
  nine-glyph set value.
- RT5: LineGauge filled width binds doshomik64 locals
  before multiplying, instead of one inline expression.
- RT6: Circle trig is quadrant-reduced Taylor series
  (rcv_sin_deg/rcv_cos_deg), error under 1e-12.
- RT3: interactive backend binds libc termios/ioctl/
  poll directly (own FFI in src/ratatui/backend.prr
  and events.prr); raw-mode
  saved state lives in `sthayi bodlano` globals (RT7).
