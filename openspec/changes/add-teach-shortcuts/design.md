# Design

- `ShortcutStore` (phrase → command, `BTreeMap`, lowercase normalised phrases) shared by three
  tools through `Rc<RefCell<…>>`: `TeachTool` (`teach …`, `forget …`), `ListShortcutsTool`
  (`shortcuts`) and `ShortcutTool` (claims a step equal to a saved phrase). The store loads the
  file at start (bad lines are skipped and reported once) and rewrites it atomically
  (write a temp file, rename) after every change.
- Order: built-ins, `teach`/`forget`/`shortcuts`, `ShortcutTool`, recon and web tools, model. A
  saved phrase therefore wins over the model but can never shadow a built-in or a prefix tool,
  because such phrases are refused at teach time (`RESERVED_WORDS`, `RESERVED_PREFIXES`).
- `teach` validates with `safety::check(command, &no slots, home)`; the refusal reason is shown.
- No `y` is needed to *save* (nothing runs); using the shortcut needs `y` as always.
