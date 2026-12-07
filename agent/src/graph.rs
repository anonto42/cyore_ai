// The research graph (add-research-graph): `graph` writes the notebook as one self-contained HTML
// file you open in a browser — nodes for notes, edges between related ones, drag / zoom / pan and
// click to read. Cyore is a tiny offline binary and cannot host a React/ReactFlow web app without
// a web server and bundled JavaScript, so instead it *generates* the view: one file, inline CSS
// and a few hundred bytes of hand-written vanilla JS, no server, no CDN, nothing loaded over the
// network. Standard library only — the note data is turned into JSON by hand (no serde).

use crate::notes::Note;

/// Build the self-contained HTML for `nodes` with `edges` (index pairs into `nodes`).
pub fn html(nodes: &[&Note], edges: &[(usize, usize)]) -> String {
    let notes_json = nodes
        .iter()
        .map(|n| {
            format!(
                "{{\"title\":{},\"date\":{},\"source\":{},\"session\":{},\"body\":{}}}",
                json_string(&n.title),
                json_string(&n.date),
                json_string(&n.source),
                json_string(&n.session),
                json_string(&n.body),
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let edges_json = edges
        .iter()
        .map(|(a, b)| format!("[{a},{b}]"))
        .collect::<Vec<_>>()
        .join(",");
    TEMPLATE
        .replace("/*NOTES*/", &notes_json)
        .replace("/*EDGES*/", &edges_json)
}

/// A JSON string literal for `s`, also safe to embed inside a `<script>` (`</` is escaped so the
/// note text can never close the tag or inject markup).
fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '<' => out.push_str("\\u003c"), // so `</script>` in a note cannot close the tag
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The page. `/*NOTES*/` and `/*EDGES*/` are replaced with JSON. Everything is inline, so the file
/// works offline with nothing installed. The JS reads the note text with `textContent`, so it is
/// shown as data, never run as markup.
const TEMPLATE: &str = r###"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Cyore research</title>
<style>
  :root { --bg:#0f1115; --panel:#171a21; --line:#2a2f3a; --node:#1d2330; --node2:#232b3d;
          --text:#dfe4ec; --dim:#8b94a7; --accent:#34c3d4; }
  * { box-sizing:border-box; }
  html,body { margin:0; height:100%; background:var(--bg); color:var(--text);
              font:14px/1.5 ui-monospace,SFMono-Regular,Menlo,Consolas,monospace; overflow:hidden; }
  #viewport { position:absolute; inset:0; cursor:grab; }
  #viewport.panning { cursor:grabbing; }
  #world { position:absolute; left:0; top:0; transform-origin:0 0; }
  #edges { position:absolute; left:0; top:0; overflow:visible; pointer-events:none; }
  .node { position:absolute; width:150px; padding:10px 12px; background:var(--node);
          border:1px solid var(--line); border-radius:12px; cursor:grab; user-select:none;
          box-shadow:0 2px 10px rgba(0,0,0,.35); transition:border-color .1s,background .1s; }
  .node:hover { border-color:var(--accent); background:var(--node2); }
  .node .t { font-weight:600; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
  .node .d { color:var(--dim); font-size:12px; margin-top:2px; }
  #panel { position:absolute; top:0; right:0; width:360px; max-width:85vw; height:100%;
           background:var(--panel); border-left:1px solid var(--line); padding:20px 22px;
           overflow:auto; transform:translateX(100%); transition:transform .18s ease; }
  #panel.open { transform:none; }
  #panel h1 { font-size:18px; margin:0 0 4px; }
  #panel .meta { color:var(--dim); font-size:12px; margin-bottom:14px; word-break:break-all; }
  #panel a { color:var(--accent); }
  #panel pre { white-space:pre-wrap; word-wrap:break-word; margin:0; font:inherit; }
  #close { position:absolute; top:12px; right:14px; color:var(--dim); cursor:pointer;
           font-size:20px; line-height:1; }
  #close:hover { color:var(--text); }
  #bar { position:absolute; left:16px; top:14px; color:var(--dim); z-index:5; }
  #bar b { color:var(--accent); }
  #legend { position:absolute; left:16px; top:40px; color:var(--dim); z-index:5; font-size:12px; }
  #legend .lg { display:flex; align-items:center; gap:6px; margin-top:3px; }
  #legend .dot { width:10px; height:10px; border-radius:3px; display:inline-block; }
  #hint { position:absolute; left:16px; bottom:14px; color:var(--dim); z-index:5; }
  #empty { position:absolute; inset:0; display:grid; place-items:center; color:var(--dim); }
</style>
</head>
<body>
<div id="bar"><b>Cyore</b> research · <span id="count"></span></div>
<div id="legend" hidden></div>
<div id="viewport">
  <div id="world">
    <svg id="edges"></svg>
  </div>
</div>
<div id="hint">drag a node · scroll to zoom · drag the background to pan · click a node to read</div>
<aside id="panel">
  <div id="close">×</div>
  <h1 id="p-title"></h1>
  <div class="meta" id="p-meta"></div>
  <pre id="p-body"></pre>
</aside>
<div id="empty" hidden>Your notebook is empty — save something with “remember &lt;title&gt;”.</div>
<script>
const NOTES = [/*NOTES*/];
const EDGES = [/*EDGES*/];
const world = document.getElementById('world');
const svg = document.getElementById('edges');
const viewport = document.getElementById('viewport');
document.getElementById('count').textContent = NOTES.length + (NOTES.length===1?' note':' notes');
if (NOTES.length === 0) { document.getElementById('empty').hidden = false; }

// One colour per research session (add-deeper-research), so a session's notes read as a cluster.
const SESSION_HUES = {};
let sessionCount = 0;
NOTES.forEach(n => {
  if (n.session && !(n.session in SESSION_HUES)) {
    SESSION_HUES[n.session] = (sessionCount++ * 67) % 360;
  }
});
function sessionColor(s) { return (s in SESSION_HUES) ? `hsl(${SESSION_HUES[s]} 60% 58%)` : null; }
// A legend of the sessions, top-right under the bar.
(function legend() {
  const names = Object.keys(SESSION_HUES);
  if (!names.length) return;
  const box = document.getElementById('legend');
  names.forEach(s => {
    const row = document.createElement('div'); row.className = 'lg';
    const dot = document.createElement('span'); dot.className = 'dot';
    dot.style.background = sessionColor(s);
    const label = document.createElement('span'); label.textContent = s;
    row.append(dot, label); box.appendChild(row);
  });
  box.hidden = false;
})();

// Circle layout: spread the nodes around a ring sized to how many there are.
const NW = 150, NH = 54;
const R = Math.max(220, NOTES.length * 34);
NOTES.forEach((n, i) => {
  const a = (i / Math.max(1, NOTES.length)) * Math.PI * 2 - Math.PI / 2;
  n.x = Math.round(Math.cos(a) * R);
  n.y = Math.round(Math.sin(a) * R);
});

const els = NOTES.map((n, i) => {
  const el = document.createElement('div');
  el.className = 'node';
  const col = sessionColor(n.session);
  if (col) { el.style.borderColor = col; el.style.borderLeftWidth = '4px'; }
  const t = document.createElement('div'); t.className = 't'; t.textContent = n.title;
  const d = document.createElement('div'); d.className = 'd';
  d.textContent = n.session ? n.date + ' · ' + n.session : n.date;
  el.append(t, d);
  world.appendChild(el);
  place(el, n);
  el.addEventListener('mousedown', e => startNodeDrag(e, i));
  return el;
});

const lines = EDGES.map(() => {
  const l = document.createElementNS('http://www.w3.org/2000/svg', 'line');
  l.setAttribute('stroke', '#2a2f3a'); l.setAttribute('stroke-width', '1.5');
  svg.appendChild(l); return l;
});

function place(el, n) { el.style.left = n.x + 'px'; el.style.top = n.y + 'px'; }
function drawEdges() {
  EDGES.forEach(([a, b], k) => {
    const A = NOTES[a], B = NOTES[b];
    lines[k].setAttribute('x1', A.x + NW/2); lines[k].setAttribute('y1', A.y + NH/2);
    lines[k].setAttribute('x2', B.x + NW/2); lines[k].setAttribute('y2', B.y + NH/2);
  });
}
drawEdges();

// Pan and zoom (a transform on #world).
let tx = innerWidth/2, ty = innerHeight/2, scale = 1;
function apply() { world.style.transform = `translate(${tx}px,${ty}px) scale(${scale})`; }
apply();

viewport.addEventListener('wheel', e => {
  e.preventDefault();
  const f = e.deltaY < 0 ? 1.1 : 1/1.1;
  const ns = Math.min(2.5, Math.max(0.3, scale * f));
  const r = viewport.getBoundingClientRect();
  const mx = e.clientX - r.left, my = e.clientY - r.top;
  tx = mx - (mx - tx) * (ns/scale); ty = my - (my - ty) * (ns/scale);
  scale = ns; apply();
}, { passive:false });

let pan = null;
viewport.addEventListener('mousedown', e => {
  if (e.target.closest('.node')) return;
  pan = { x:e.clientX, y:e.clientY, tx, ty }; viewport.classList.add('panning');
});

let drag = null, moved = false;
function startNodeDrag(e, i) {
  e.stopPropagation();
  drag = { i, x:e.clientX, y:e.clientY, nx:NOTES[i].x, ny:NOTES[i].y }; moved = false;
}
window.addEventListener('mousemove', e => {
  if (drag) {
    const dx = (e.clientX - drag.x)/scale, dy = (e.clientY - drag.y)/scale;
    if (Math.abs(dx) + Math.abs(dy) > 2) moved = true;
    NOTES[drag.i].x = drag.nx + dx; NOTES[drag.i].y = drag.ny + dy;
    place(els[drag.i], NOTES[drag.i]); drawEdges();
  } else if (pan) {
    tx = pan.tx + (e.clientX - pan.x); ty = pan.ty + (e.clientY - pan.y); apply();
  }
});
window.addEventListener('mouseup', e => {
  if (drag && !moved) openPanel(drag.i);
  drag = null; pan = null; viewport.classList.remove('panning');
});

const panel = document.getElementById('panel');
function openPanel(i) {
  const n = NOTES[i];
  document.getElementById('p-title').textContent = n.title;
  const meta = document.getElementById('p-meta');
  meta.textContent = n.session ? n.date + ' · ' + n.session + '  ' : n.date + '  ';
  if (n.source) {
    const a = document.createElement('a'); a.href = n.source; a.textContent = n.source;
    a.target = '_blank'; a.rel = 'noopener noreferrer'; meta.append('· '); meta.append(a);
  }
  document.getElementById('p-body').textContent = n.body;
  panel.classList.add('open');
}
document.getElementById('close').addEventListener('click', () => panel.classList.remove('open'));
window.addEventListener('keydown', e => { if (e.key === 'Escape') panel.classList.remove('open'); });
</script>
</body>
</html>
"###;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::Note;
    use std::time::SystemTime;

    fn note(title: &str, body: &str, source: &str) -> Note {
        note_in(title, body, source, "")
    }

    fn note_in(title: &str, body: &str, source: &str, session: &str) -> Note {
        Note {
            title: title.into(),
            date: "2026-12-07".into(),
            source: source.into(),
            body: body.into(),
            session: session.into(),
            path: None,
            saved_at: SystemTime::UNIX_EPOCH,
        }
    }

    #[test]
    fn test_json_string_escapes_script_and_quotes() {
        let s = json_string("a\"b</script>\n&<>");
        assert!(s.starts_with('"') && s.ends_with('"'));
        assert!(s.contains("\\\""), "quote escaped");
        assert!(
            s.contains("\\u003c"),
            "< escaped so </script> cannot close the tag"
        );
        assert!(!s.contains("</script>"), "{s}");
        assert!(s.contains("\\n"), "newline escaped");
    }

    #[test]
    fn test_html_is_self_contained_and_embeds_notes() {
        let a = note(
            "rust",
            "a systems language",
            "https://en.wikipedia.org/wiki/Rust",
        );
        let b = note("cargo", "builds rust", "");
        let page = html(&[&a, &b], &[(0, 1)]);
        assert!(page.starts_with("<!DOCTYPE html>"));
        // Offline: no network loads (no http(s) URLs except the note's own source as link text).
        assert!(!page.contains("src=\"http"), "no external scripts");
        assert!(
            !page.contains("href=\"http") || page.contains("wikipedia"),
            "only the note source"
        );
        assert!(
            !page.contains("cdn") && !page.contains("<script src"),
            "no CDN"
        );
        // The notes and the edge are embedded.
        assert!(page.contains("\"title\":\"rust\""), "note embedded");
        assert!(page.contains("\"title\":\"cargo\""));
        assert!(page.contains("[0,1]"), "edge embedded");
        // The placeholders are gone.
        assert!(!page.contains("/*NOTES*/") && !page.contains("/*EDGES*/"));
    }

    #[test]
    fn test_empty_graph_renders() {
        let page = html(&[], &[]);
        assert!(page.contains("notebook is empty") || page.contains("NOTES = []"));
        assert!(!page.contains("/*NOTES*/"));
    }

    #[test]
    fn test_session_is_embedded_and_coloured() {
        let a = note_in("linux", "the kernel", "", "kernels");
        let b = note("cooking", "a recipe", "");
        let page = html(&[&a, &b], &[]);
        // The session is embedded as data and the colour-by-session code is present.
        assert!(page.contains("\"session\":\"kernels\""), "{page}");
        assert!(page.contains("SESSION_HUES"), "colours notes by session");
        // The note with no session carries an empty one, not a missing field.
        assert!(page.contains("\"session\":\"\""), "{page}");
    }
}
