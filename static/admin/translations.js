// Studio-only plugin. No remote scripts, credentials or automatic translation requests.
const translations = (() => {
  const dialog = document.getElementById('translation-review');
  const list = document.getElementById('translation-list');
  const status = document.getElementById('translation-status');
  const run = document.getElementById('translation-run');
  const apply = document.getElementById('translation-apply');
  const machine = document.getElementById('translation-machine');
  const baselines = new WeakMap();
  const bytes = new TextEncoder();
  let rows = [];
  let controller;

  function pairs(form) {
    const originals = baselines.get(form);
    return Array.from(form.querySelectorAll('[name$="_en"]')).map(en => {
      const key = en.name.slice(0, -3);
      const id = form.elements.namedItem(key + '_id');
      const before = originals?.get(key);
      const text = en.value.trim();
      const old = id.value.trim();
      const missing = text && !old;
      const changed = before && before.text !== text && before.old === old && old && text !== old;
      const screen = key.match(/^screen_(\d+)_/);
      const prefix = screen ? 'Screen ' + (Number(screen[1]) + 1) + ' · ' : '';
      const label = prefix + en.closest('label').querySelector('.field-label').textContent.split(' (')[0];
      return { en, id, key, text, old, label, missing, changed };
    });
  }

  function update(form) {
    const fields = pairs(form);
    for (const { id, missing, changed } of fields) {
      id.closest('label').classList.toggle('needs-review', Boolean(missing || changed));
    }
    const missing = fields.filter(f => f.missing).length;
    const changed = fields.filter(f => f.changed).length;
    form.querySelector('.translation-note').textContent = missing || changed
      ? missing + ' missing · ' + changed + ' to review. Check the highlighted fields.'
      : 'Write in English, then review Indonesian suggestions before saving.';
  }

  function reset(form) {
    for (const en of form.querySelectorAll('[name="title_en"], [name="period_en"]')) {
      en.dataset.previous = en.value;
    }
    baselines.set(form, new Map(pairs(form).map(({ key, text, old }) => [key, { text, old }])));
    update(form);
  }

  function reviewed(form) {
    const pending = pairs(form).filter(f => f.changed);
    if (!pending.length) return true;
    return confirm('English changed for ' + pending.map(f => f.label).join(', ') +
      '. Keep the current Indonesian text and save?');
  }

  // MyMemory accepts up to 500 UTF-8 bytes per segment. Keep headings and line breaks.
  function segments(line) {
    const chunks = [];
    let piece = '';
    for (const word of line.split(/(\s+)/)) {
      if (bytes.encode(word).length > 500) throw new Error('A word exceeds 500 bytes. Edit it manually.');
      if (bytes.encode(piece + word).length > 500) {
        chunks.push(piece.trim());
        piece = '';
      }
      piece += word;
    }
    if (piece.trim()) chunks.push(piece.trim());
    return chunks.filter(Boolean);
  }

  async function translate(text, signal, cache, allowMachine) {
    const translated = [];
    for (const line of text.split('\n')) {
      const prefix = line.match(/^\s*(?:#{1,6}\s+|[-*]\s+)?/)[0];
      const parts = [];
      for (const segment of segments(line.slice(prefix.length))) {
        if (!cache.has(segment)) {
          const url = new URL('https://api.mymemory.translated.net/get');
          url.search = new URLSearchParams({ q: segment, langpair: 'en|id', mt: allowMachine ? '1' : '0' });
          const response = await fetch(url, {
            credentials: 'omit', referrerPolicy: 'no-referrer', cache: 'no-store',
            redirect: 'error', signal,
          });
          if (response.status === 429) throw new Error('Daily limit reached. Try later or edit manually.');
          if (!response.ok) throw new Error('Translation service unavailable.');
          const data = await response.json();
          if (data.quotaFinished || Number(data.responseStatus) === 429) {
            throw new Error('Daily limit reached. Try later or edit manually.');
          }
          if (Number(data.responseStatus) !== 200) {
            throw new Error('No translation returned. Try again or edit manually.');
          }
          // MyMemory can return unrelated fuzzy matches with a successful status.
          const exact = data.matches?.find(match => match.segment === segment);
          const value = exact?.translation ?? (allowMachine ? data.responseData?.translatedText : null);
          cache.set(segment, typeof value === 'string' ? value.trim() : '');
        }
        if (!cache.get(segment)) return null;
        parts.push(cache.get(segment));
      }
      translated.push(prefix + parts.join(' '));
    }
    return translated.join('\n');
  }

  function summary() {
    const chosen = rows.filter(row => row.check.checked);
    const count = chosen.reduce((n, row) => n + [...row.text].length, 0);
    status.textContent = count + ' characters selected · 5,000/day free, subject to shared quota.';
    run.disabled = count === 0 || count > 5000;
    apply.disabled = !chosen.some(row => !row.draft.hidden);
  }

  function open(form) {
    machine.checked = machine.disabled = false;
    list.replaceChildren();
    rows = pairs(form).filter(row => row.text).map(row => {
      const card = document.createElement('div');
      card.className = 'translation-row';
      const label = document.createElement('label');
      label.className = 'check-field';
      const check = document.createElement('input');
      check.type = 'checkbox';
      check.checked = Boolean(row.missing || row.changed);
      check.onchange = summary;
      label.append(check, row.label + (row.changed ? ' · English changed' : ''));
      const source = document.createElement('p');
      source.textContent = row.text;
      const current = document.createElement('p');
      current.lang = 'id';
      current.textContent = row.old ? 'ID · ' + row.old : '';
      const draft = document.createElement('textarea');
      draft.className = 'field-control';
      draft.lang = 'id';
      draft.setAttribute('aria-label', row.label + ' · Indonesian draft');
      draft.hidden = true;
      card.append(label, source, current, draft);
      list.append(card);
      return { ...row, check, draft };
    });
    apply.hidden = true;
    run.hidden = false;
    summary();
    if (!rows.length) status.textContent = 'Enter English text first.';
    dialog.showModal();
    list.scrollTop = 0;
  }

  run.onclick = async () => {
    const chosen = rows.filter(row => row.check.checked);
    const cache = new Map();
    const current = controller = new AbortController();
    const timeout = setTimeout(() => current.abort(), 90000);
    run.disabled = true;
    machine.disabled = true;
    for (const row of rows) row.check.disabled = true;
    let completed = 0;
    let skipped = 0;
    let message = 'Review and edit the drafts. Apply fills the form without publishing.';
    try {
      for (const row of chosen) {
        status.textContent = 'Translating ' + (completed + skipped + 1) + ' of ' + chosen.length + '…';
        const value = await translate(row.text, current.signal, cache, machine.checked);
        if (!value) {
          skipped++;
          continue;
        }
        row.draft.value = value;
        row.draft.hidden = false;
        completed++;
      }
      if (skipped) message = skipped + ' without a match. Edit manually or allow machine translation' +
        (completed ? ' in a new review. Apply any drafts you want to keep first.' : ' and retry.');
    } catch (err) {
      message = current.signal.aborted ? 'Translation timed out.' : err.message;
      if (completed) message += ' You can apply the completed fields.';
    } finally {
      clearTimeout(timeout);
      if (current !== controller) return;
      for (const row of rows) {
        row.check.disabled = completed > 0 && row.draft.hidden;
        if (row.check.disabled) row.check.checked = false;
      }
      run.hidden = completed > 0;
      machine.disabled = completed > 0;
      apply.hidden = !completed;
      summary();
      status.textContent = message;
      if (completed) chosen.find(row => !row.draft.hidden).draft.focus();
    }
  };

  apply.onclick = () => {
    for (const row of rows) {
      if (!row.check.checked || row.draft.hidden) continue;
      if (!row.id.isConnected || row.en.value.trim() !== row.text || row.id.value.trim() !== row.old) {
        status.textContent = 'Content changed. Close and reopen to refresh the selection.';
        return;
      }
    }
    for (const row of rows) {
      if (!row.check.checked || row.draft.hidden) continue;
      row.id.value = row.draft.value.trim();
      baselines.get(row.id.form)?.set(row.key, { text: row.text, old: row.id.value });
      row.id.dispatchEvent(new Event('input', { bubbles: true }));
    }
    dialog.close();
  };

  dialog.onclose = () => {
    controller?.abort();
    controller = null;
    list.replaceChildren();
    rows = [];
  };

  for (const button of document.querySelectorAll('[data-translate]')) {
    const form = button.form;
    form.addEventListener('input', e => {
      // Reuse names and dates locally while the two fields still match.
      if (/^(title|period)_en$/.test(e.target.name)) {
        const id = form.elements[e.target.name.replace(/_en$/, '_id')];
        if (!id.value || id.value === e.target.dataset.previous) id.value = e.target.value;
        e.target.dataset.previous = e.target.value;
      }
      if (/_en$|_id$/.test(e.target.name)) update(form);
    });
    button.onclick = () => open(form);
  }
  return { reset, reviewed, update };
})();
