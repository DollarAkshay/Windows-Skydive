// Chrome serializes this entire function into the selected document's isolated world.
function readPage({selector = 'body', includeChildren = true, properties, offset = 0, limit = 30, start = 0}, expectedOrigin) {
  if ((expectedOrigin && location.origin !== expectedOrigin) || document.visibilityState !== 'visible' || !document.hasFocus()) {
    return {error: true, text: 'The tab changed or lost focus. Check the active tab.'};
  }
  let matches;
  try {
    matches = document.querySelectorAll(selector);
  } catch {
    return {error: true, text: 'Invalid CSS selector.'};
  }

  function field(el, key) {
    if (key === 'innerText') return el.innerText ?? '';
    if (key === 'currentSrc') return el.currentSrc || el.src || null;
    if (key === 'src' || key === 'href') return typeof el[key] === 'string' ? el[key] : null;
    if (key === 'naturalWidth' || key === 'naturalHeight') return el[key] ?? null;
    return el.getAttribute(key);
  }

  function escape(s) {
    return s.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('"', '&quot;');
  }

  function* html(node) {
    if (node.nodeType === 3) {
      yield escape(node.data.replace(/\s+/g, ' '));
      return;
    }
    if (node.nodeType !== 1 || node.hidden) return;
    const tag = node.localName;
    if (['script','style','template','noscript','svg','iframe','object','embed','textarea'].includes(tag)) return;
    let open = '<' + tag;
    for (const key of ['id','class','role','aria-label','alt','title','name','type','placeholder','href','src']) {
      if (!node.hasAttribute(key) && !(key === 'src' && tag === 'img')) continue;
      const value = field(node, key === 'src' && tag === 'img' ? 'currentSrc' : key);
      if (value && !/^(data|javascript):/i.test(value)) open += ' ' + key + '="' + escape(value) + '"';
    }
    yield open + '>';
    if (['img','input','br','hr','source','track','wbr','area','link','meta','col'].includes(tag)) return;
    for (const child of node.childNodes) {
      if (includeChildren || child.nodeType === 3) yield* html(child);
    }
    yield '</' + tag + '>';
  }

  const rows = [];
  let remaining = 25_000;
  let next = null;
  for (let i = offset; i < matches.length; i++) {
    if (rows.length === limit || remaining < 2) {
      next = {offset: i};
      break;
    }
    const el = matches[i];
    const pieces = properties
      ? [JSON.stringify(Object.fromEntries(properties.map(key => [key, field(el, key)])))]
      : html(el);
    let skip = i === offset ? start : 0;
    let row = '';
    for (let piece of pieces) {
      if (skip >= piece.length) {
        skip -= piece.length;
        continue;
      }
      piece = piece.slice(skip);
      skip = 0;
      if (row.length + piece.length > remaining) {
        // Keep complete rows together. Split only a match larger than a fresh page.
        if (rows.length) {
          next = {offset: i};
          break;
        }
        row += piece.slice(0, remaining - row.length);
        if (/[\uD800-\uDBFF]$/.test(row)) row = row.slice(0, -1);
        next = {offset: i, start: start + row.length};
        break;
      }
      row += piece;
    }
    if (next && rows.length) break;
    rows.push(row);
    remaining -= row.length + 1;
    if (next) break;
  }
  return {count: rows.length, text: JSON.stringify({matches: matches.length, next}) + '\n' + rows.join('\n')};
}
