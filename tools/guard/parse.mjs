// Reads Rust and TypeScript test files just far enough to tell "a whole new test"
// from "something put into an old one" (docs/decisions/0010-automatic-checks.md).
// Anything it cannot read counts as a change that needs a review.

import { posix } from 'node:path';

/** `text` with comments and the insides of strings blanked; null when unreadable. */
export function mask(text, lang) {
  const out = text.split('');
  const blank = (a, b) => { for (let k = a; k < b; k++) if (out[k] !== '\n') out[k] = ' '; };
  const fail = { at: false };
  const quoted = (i, q) => { // index after the closing quote
    for (let k = i + 1; k < text.length; k++) {
      if (text[k] === '\\') k++;
      else if (text[k] === q) { blank(i + 1, k); return k + 1; }
      else if (text[k] === '\n' && lang === 'ts') break;
    }
    fail.at = true;
    return text.length;
  };
  const scan = (start, nested) => {
    let i = start;
    let depth = 0;
    while (i < text.length && !fail.at) {
      const c = text[i];
      if (text.startsWith('//', i)) {
        let e = text.indexOf('\n', i);
        if (e < 0) e = text.length;
        blank(i, e);
        i = e;
      } else if (text.startsWith('/*', i)) {
        let level = 1;
        let k = i + 2;
        for (; k < text.length && level; k++) {
          if (text.startsWith('*/', k)) { level--; k++; } else if (lang === 'rs' && text.startsWith('/*', k)) { level++; k++; }
        }
        if (level) fail.at = true;
        blank(i, k);
        i = k;
      } else if (lang === 'rs' && /[rbc]/.test(c) && !/\w/.test(text[i - 1] ?? ' ') && /^[bc]?r#*"/.test(text.slice(i, i + 20))) {
        const open = /^[bc]?r(#*)"/.exec(text.slice(i, i + 20));
        const e = text.indexOf(`"${open[1]}`, i + open[0].length);
        if (e < 0) { fail.at = true; break; }
        blank(i + open[0].length, e);
        i = e + 1 + open[1].length;
      } else if (c === '"') i = quoted(i, c);
      else if (c === "'" && lang === 'rs') {
        const ch = /^'(\\(u\{[^}]*\}|x..|.)|[^\\'])'/su.exec(text.slice(i, i + 16));
        if (ch) { blank(i + 1, i + ch[0].length - 1); i += ch[0].length; } else i++; // a lifetime
      } else if (c === "'") i = quoted(i, c);
      else if (c === '`' && lang === 'ts') {
        const from = i;
        for (i++; i < text.length && text[i] !== '`' && !fail.at;) {
          if (text[i] === '\\') i += 2;
          else if (text.startsWith('${', i)) i = scan(i + 2, true);
          else i++;
        }
        if (i >= text.length) fail.at = true;
        blank(from + 1, i);
        i++;
      } else if (c === '/' && lang === 'ts' && /(^|[(,=:[&|?{};+\-*%~^<>]|(^|[^\w$)\]!])!|\b(return|typeof|case|of|in))\s*$/.test(out.slice(Math.max(0, i - 200), i).join(''))) {
        let set = false;
        let k = i + 1;
        for (; k < text.length && text[k] !== '\n' && (set || text[k] !== '/'); k++) {
          if (text[k] === '\\') k++; else if (text[k] === '[') set = true; else if (text[k] === ']') set = false;
        }
        if (text[k] !== '/') { fail.at = true; break; }
        blank(i + 1, k);
        i = k + 1;
      } else {
        if (nested && c === '{') depth++;
        if (nested && c === '}' && depth-- === 0) return i + 1;
        i++;
      }
    }
    if (nested) fail.at = true;
    return i;
  };
  scan(0, false);
  return fail.at ? null : out.join('');
}

const ATTRS = /^(\s*#!?\[(?:[^[\]]|\[[^\]]*\])*\])+\s*/;
const VIS = '(?:pub(?:\\([^)]*\\))?\\s+)?';
const RS_TO_SEMICOLON = new RegExp(`^${VIS}(?:const(?!\\s+(?:unsafe\\s+)?fn\\b)|static|let|use|type)\\b`);
const TS_BLOCK = /^(export\s+)?(default\s+)?(declare\s+)?(abstract\s+)?(async\s+)?(function|class|interface|enum|namespace|if|else|for|while|do|try|catch|finally|switch)\b|^\{/;
const PAIRS = { ')': '(', ']': '[', '}': '{' };

/** The outermost items of a file: [{ text, code }]; null when unreadable. */
export function items(text, lang) {
  const code = mask(text, lang);
  if (code === null) return null;
  const out = [];
  const open = [];
  let start = -1;
  const end = (i) => { out.push({ text: text.slice(start, i), code: code.slice(start, i) }); start = -1; };
  for (let i = 0; i < code.length; i++) {
    const c = code[i];
    if (start < 0) { if (/\s/.test(c)) continue; start = i; }
    if (c === '(' || c === '[' || c === '{') open.push(c);
    else if (PAIRS[c]) {
      if (open.pop() !== PAIRS[c]) return null;
      if (c === '}' && !open.length) {
        const head = code.slice(start, i).replace(ATTRS, '');
        const next = /\S/.exec(code.slice(i + 1))?.[0] ?? '';
        if (lang === 'rs' ? !RS_TO_SEMICOLON.test(head) : TS_BLOCK.test(head) && !/[{>[|&,).]/.test(next)) end(i + 1);
      }
    } else if (c === ';' && !open.length) end(i + 1);
  }
  if (open.length) return null;
  if (start >= 0) end(code.trimEnd().length);
  return out;
}

/** `mod x { … }` and `describe('…', () => { … });` hold tests: { head, body, tail }. */
function container(item, lang) {
  const at = lang === 'rs'
    ? new RegExp(`^(?:\\s*#\\[(?:[^[\\]]|\\[[^\\]]*\\])*\\])*\\s*${VIS}mod\\s+\\w+\\s*\\{`).exec(item.code)
    : /^describe\((?:[^{}])*?=>\s*\{/.exec(item.code);
  if (!at) return null;
  const close = item.code.lastIndexOf('}');
  return { head: item.text.slice(0, at[0].length), body: item.text.slice(at[0].length, close), tail: item.text.slice(close) };
}

/** Names that a new item brings in; null when it is not a plain new test or helper. */
function brings(item, lang) {
  const c = item.code.replace(lang === 'rs' ? ATTRS : /^export\s+/, '').trim();
  if (lang === 'rs') {
    const use = new RegExp(`^${VIS}use\\s([^;]*);$`).exec(c);
    if (use) return /\*|\bas\b|\bself\b/.test(use[1]) ? null : [...use[1].matchAll(/(\w+)\s*(?=[,}]|$)/g)].map((m) => m[1]);
    const named = new RegExp(`^${VIS}(?:(?:const|unsafe|async)\\s+)*(?:fn|const|static|struct|enum|type|mod)\\s+(\\w+)`).exec(c);
    return named ? [named[1]] : null;
  }
  if (/^(it|test|describe)(\.each)?\(/.test(c)) return [];
  const imp = /^import\s+(?:type\s+)?([^'"]+?)\s+from\b/.exec(c);
  if (imp) return imp[1].replace(/\*|\btype\b|\w+\s+as\b/g, ' ').match(/[\w$]+/g) ?? [];
  const named = /^(?:async\s+)?(?:function\*?|const|let|interface|type|class|enum)\s+([\w$]+)/.exec(c);
  return named ? [named[1]] : null;
}

const show = (item) => (item.code.replace(ATTRS, '').trim().split('\n')[0] ?? '').slice(0, 60);

/** Old items must all come back unchanged and in order; new ones may stand between them. */
function compare(was, now, lang, known) {
  const bad = [];
  let i = 0;
  for (const n of now) {
    const o = was[i];
    const same = o && o.within === n.within; // the modules around it, with their attributes
    if (same && o.text === n.text) { i++; continue; }
    const [a, b] = [same && container(o, lang), container(n, lang)];
    if (a && b && a.head === b.head && a.tail === b.tail) {
      const [x, y] = [items(a.body, lang), items(b.body, lang)];
      bad.push(...(x && y ? compare(x, y, lang, known) : ['cannot be read']));
      i++;
      continue;
    }
    const names = brings(n, lang);
    if (names === null) bad.push(`not a whole new test: ${show(n)}`);
    else for (const x of names) if (known.has(x)) bad.push(`redefines ${x}`);
  }
  return i < was.length ? [`changed: ${show(was[i])}`] : bad;
}

const TESTS = /#\[\s*(cfg\((?!\s*not\b)[^\]]*\btest\b|test\s*\])/;
/** The items of a source file that hold tests, also inside its modules. */
function testItems(list, lang, within = '') {
  return list.flatMap((it) => {
    if (!TESTS.test(it.code)) return [];
    const box = container(it, lang);
    if (!box || TESTS.test(it.code.slice(0, box.head.length))) return [{ ...it, within }];
    const inner = items(box.body, lang);
    return inner ? testItems(inner, lang, within + box.head) : [{ ...it, within }];
  });
}

/**
 * What a change to a source file does to whether its code, tests included, is
 * compiled at all: a new #[cfg(…)] other than cfg(test), or a `mod x;` that is gone.
 */
export function switchedOff(was, now) {
  const [a, b] = [mask(was, 'rs'), mask(now, 'rs')];
  if (a === null || b === null) return ['cannot be read'];
  const cfgs = (text, code) => [...code.matchAll(/#!?\[\s*cfg(_attr)?\b/g)].map((m) => {
    let depth = 0;
    let e = m.index;
    do { if (code[e] === '[') depth++; else if (code[e] === ']') depth--; e++; } while (e < code.length && (depth || code[e - 1] !== ']'));
    return text.slice(m.index, e).replace(/\s+/g, '');
  }).filter((c) => c !== '#[cfg(test)]');
  const [mods, after] = [fileModules(was, a), fileModules(now, b)];
  const left = cfgs(was, a);
  const added = cfgs(now, b).filter((c) => { const i = left.indexOf(c); if (i < 0) return true; left.splice(i, 1); return false; });
  const gone = mods.filter(({ name, from }) => {
    const i = after.findIndex((m) => m.name === name && m.from === from);
    if (i >= 0) after.splice(i, 1);
    return i < 0;
  });
  return [...added.map((c) => `adds ${c}`), ...gone.map(({ name }) => (after.some((m) => m.name === name)
    ? `takes module ${name} from another file (#[path], or another place in the file)` : `no longer compiles module ${name}`))];
}

/**
 * Every `mod x;` of a Rust file, with what decides which file it loads: its own
 * #[path] and all that is written around it (an inline module, a macro).
 */
function fileModules(text, code) {
  const head = (from, to) => {
    const paths = [...code.slice(from, to).matchAll(/#!?\[\s*path\s*=[^\]]*\]/g)].map((m) => text.slice(from + m.index, from + m.index + m[0].length));
    const rest = code.slice(from, to).replace(/#!?\[[^\]]*\]/g, ' ').replace(/\bpub\b(\s*\([^)]*\))?/g, ' ');
    return [...paths, rest].join(' ').replace(/\s+/g, ' ').trim();
  };
  const out = [];
  const open = [];
  let from = 0;
  for (let i = 0; i < code.length; i++) {
    const c = code[i];
    if ('([{'.includes(c)) {
      open.push({ from, head: head(from, i) + c });
      from = i + 1;
    } else if (')]}'.includes(c)) {
      const o = open.pop();
      from = c === '}' || !o ? i + 1 : o.from; // `#[…]` and `pub(…)` belong to what follows
    } else if (c === ';') {
      const m = /\bmod\s+(?:r#)?(\w+)\s*$/.exec(code.slice(from, i));
      if (m) out.push({ name: m[1], from: [...open.map((o) => o.head), head(from, i).replace('r#', '')].join(' ') });
      from = i + 1;
    }
  }
  return out;
}

/**
 * What the new text does to tests that the old text already had. `whole`: the
 * file is a test file; otherwise only its #[cfg(test)] and #[test] items count.
 */
export function oldTestsTouched(path, was, now, whole) {
  if (was === now) return [];
  const lang = /\.rs$/.test(path) ? 'rs' : /\.(ts|tsx|mts|js|mjs)$/.test(path) ? 'ts' : null;
  if (!lang) return whole ? ['changes a file that tests read'] : [];
  let [a, b] = [items(was, lang), items(now, lang)];
  if (!a || !b) return whole || TESTS.test(was) ? ['cannot be read'] : [];
  if (!whole) [a, b] = [testItems(a, lang), testItems(b, lang)];
  return compare(a, b, lang, new Set(a.map((x) => x.code).join('\n').match(/(?<![\w)\]?!]\.)(?<![\w$])[A-Za-z_$][\w$]*/g)));
}

/** Files that `#[cfg(test)] mod x;` in `text` makes test code: [{ dir, name } or { file }]. */
export function testModules(path, text) {
  const code = mask(text, 'rs') ?? text;
  const dir = path.slice(0, path.lastIndexOf('/') + 1);
  const out = [];
  for (const m of code.matchAll(/((?:#\[[^\]]*\]\s*)+)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;/g)) {
    const cfg = [...m[1].matchAll(/#\[\s*cfg\(([^\]]*)\)\s*\]/g)].map((c) => c[1]);
    if (!cfg.some((c) => /\btest\b/.test(c) && !/\bnot\s*\(\s*test/.test(c))) continue;
    const at = [...text.slice(m.index, m.index + m[1].length).matchAll(/\bpath\s*=\s*(?:r(#*)"([^]*?)"\1|"((?:[^"\\]|\\[^])*)")/g)].find((a) => code[m.index + a.index] === 'p'); // not one in a comment
    const file = at?.[2] ?? at?.[3].replace(/\\(?:x([0-9a-f]{2})|u\{([0-9a-f_]+)\}|([^]))/gi, (_, x, u, c) => c ?? String.fromCodePoint(parseInt((x ?? u).replace(/_/g, ''), 16)));
    out.push(at ? { file: posix.join(dir, file) } : { dir, name: m[2] });
  }
  return out;
}
