/**
 * scripts/lib/mini-html.mjs — parseur HTML minimal, sans dépendance.
 *
 * Suffisant pour des pages produites par un générateur (balises bien fermées) :
 * éléments vides, auto-fermeture `/>`, texte brut de <script>/<style>, commentaires,
 * entités nommées courantes et numériques. Renvoie un arbre { tag, attrs, children }
 * dont les feuilles texte sont { text }.
 */

const VOID = new Set(['area', 'base', 'br', 'col', 'embed', 'hr', 'img', 'input', 'link', 'meta', 'source', 'track', 'wbr']);
const RAW = new Set(['script', 'style']);
const ENT = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ', zwnj: '‌', zwj: '‍', thinsp: ' ', ensp: '\u2002', emsp: '\u2003', lrm: '\u200e', rlm: '\u200f', hellip: '…', laquo: '«', raquo: '»', rsquo: '’', lsquo: '‘', mdash: '—', ndash: '–', times: '×', minus: '−' };

export function decodeEntities(s) {
  return s.replace(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (m, e) => {
    if (e[0] === '#') {
      const n = e[1] === 'x' || e[1] === 'X' ? parseInt(e.slice(2), 16) : parseInt(e.slice(1), 10);
      return Number.isFinite(n) ? String.fromCodePoint(n) : m;
    }
    return ENT[e.toLowerCase()] ?? m;
  });
}

function parseAttrs(src) {
  const attrs = {};
  const re = /([^\s=/>]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?/g;
  let m;
  while ((m = re.exec(src))) attrs[m[1].toLowerCase()] = decodeEntities(m[2] ?? m[3] ?? m[4] ?? '');
  return attrs;
}

export function parseHTML(html) {
  const root = { tag: '#root', attrs: {}, children: [] };
  const stack = [root];
  const top = () => stack[stack.length - 1];
  let i = 0;
  while (i < html.length) {
    const lt = html.indexOf('<', i);
    if (lt < 0) {
      top().children.push({ text: decodeEntities(html.slice(i)) });
      break;
    }
    if (lt > i) top().children.push({ text: decodeEntities(html.slice(i, lt)) });
    if (html.startsWith('<!--', lt)) {
      const end = html.indexOf('-->', lt + 4);
      i = end < 0 ? html.length : end + 3;
      continue;
    }
    if (html[lt + 1] === '!' || html[lt + 1] === '?') {
      const end = html.indexOf('>', lt);
      i = end < 0 ? html.length : end + 1;
      continue;
    }
    if (html[lt + 1] === '/') {
      const end = html.indexOf('>', lt);
      const name = html.slice(lt + 2, end).trim().toLowerCase();
      for (let k = stack.length - 1; k > 0; k--) {
        if (stack[k].tag === name) {
          stack.length = k;
          break;
        }
      }
      i = end + 1;
      continue;
    }
    // Balise ouvrante : on cherche le '>' final hors guillemets.
    let j = lt + 1;
    let q = null;
    for (; j < html.length; j++) {
      const c = html[j];
      if (q) {
        if (c === q) q = null;
      } else if (c === '"' || c === "'") q = c;
      else if (c === '>') break;
    }
    const inner = html.slice(lt + 1, j);
    const selfClose = inner.endsWith('/');
    const nameEnd = inner.search(/[\s/]|$/);
    const tag = inner.slice(0, nameEnd).toLowerCase();
    const node = { tag, attrs: parseAttrs(inner.slice(nameEnd, selfClose ? -1 : undefined)), children: [] };
    top().children.push(node);
    i = j + 1;
    if (RAW.has(tag)) {
      const close = html.toLowerCase().indexOf(`</${tag}`, i);
      const end = close < 0 ? html.length : close;
      node.children.push({ text: html.slice(i, end) });
      i = close < 0 ? html.length : html.indexOf('>', close) + 1;
      continue;
    }
    if (!selfClose && !VOID.has(tag)) stack.push(node);
  }
  return root;
}

/* ── Requêtes simples : tag, .classe, [attr], [attr="v"], combinées sans espace ── */
function matches(n, sel) {
  if (!n.tag || n.tag[0] === '#') return false;
  const re = /([a-z0-9-]+)|\.([\w-]+)|\[([\w-]+)(?:="([^"]*)")?\]/gi;
  let m;
  while ((m = re.exec(sel))) {
    if (m[1] && n.tag !== m[1].toLowerCase()) return false;
    if (m[2] && !cls(n).includes(m[2])) return false;
    if (m[3] && (n.attrs[m[3]] === undefined || (m[4] !== undefined && n.attrs[m[3]] !== m[4]))) return false;
  }
  return true;
}
export const cls = (n) => (n.attrs?.class || '').split(/\s+/).filter(Boolean);
export const hasClass = (n, c) => cls(n).includes(c);
export const elements = (n) => (n.children || []).filter((c) => c.tag);

export function queryAll(n, sel, out = []) {
  for (const c of n.children || []) {
    if (!c.tag) continue;
    if (matches(c, sel)) out.push(c);
    queryAll(c, sel, out);
  }
  return out;
}
export const query = (n, sel) => queryAll(n, sel)[0] || null;
export const child = (n, sel) => elements(n).find((c) => matches(c, sel)) || null;
export const children = (n, sel) => elements(n).filter((c) => matches(c, sel));

export function textOf(n) {
  if (n.text !== undefined) return n.text;
  return (n.children || []).map(textOf).join('');
}
