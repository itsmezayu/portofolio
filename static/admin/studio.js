(() => {
  const $ = (id) => document.getElementById(id);
  // Remove the previous version's browser-stored session without reading it.
  try { sessionStorage.removeItem('zayu_studio_session'); } catch { /* storage blocked */ }

  const state = {
    settings: null,
    projects: [],
    messages: [],
    builtinImages: [],
    activeProjectId: null, // null = creating new project
    screens: [],
  };

  let toastTimer;
  function dismissToast() {
    clearTimeout(toastTimer);
    $('toast').textContent = '';
  }

  $('studio-view').addEventListener('input', dismissToast);

  function notify(msg, error = false) {
    const el = $('toast');
    el.textContent = msg;
    el.dataset.error = String(error);
    clearTimeout(toastTimer);
    toastTimer = setTimeout(dismissToast, 4200);
  }

  async function request(url, options) {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 30000);
    try {
      const headers = new Headers(options.headers);
      headers.set('X-Studio', '1');
      return await fetch(url, {
        ...options, headers, cache: 'no-store', credentials: 'same-origin',
        mode: 'same-origin', signal: controller.signal,
      });
    } catch {
      throw new Error(controller.signal.aborted
        ? 'The request timed out. Please try again.'
        : 'Unable to connect. Check your connection and try again.');
    } finally {
      clearTimeout(timer);
    }
  }

  async function authenticate(action, payload) {
    const res = await request('/api/admin/' + action, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload),
    });
    if (res.status === 401 || res.status === 403) {
      if (action === 'refresh') return null;
      throw new Error('Incorrect email or password. Please try again.');
    }
    if (res.status === 429) throw new Error('Too many requests. Try again shortly.');
    if (!res.ok) throw new Error('Sign-in service unavailable. Please try again.');
    const data = await res.json();
    if (data.ok !== true) throw new Error('Could not verify the session. Refresh and try again.');
    return true;
  }

  // One in-flight refresh per tab. The server rotates the HttpOnly cookie.
  let refreshing;
  let sessionVersion = 0;
  let rotation = 0;
  async function apiFetch(url, options = {}, retry = true) {
    const version = sessionVersion;
    const before = rotation;
    const res = await request(url, options);
    if (version !== sessionVersion) throw new Error('Session changed.');
    if (res.status === 401 && res.headers.get('X-Studio-Session') === 'missing') {
      const reason = !initialLoad ? 'Session ended. Please sign in again.' : '';
      showLogin(reason);
      throw new Error(reason || 'Sign in required.');
    }
    if (res.status === 401 && retry) {
      if (before === rotation) {
        refreshing ??= authenticate('refresh', {})
          .then(ok => { if (ok) rotation++; })
          .finally(() => { refreshing = null; });
        await refreshing;
        if (version !== sessionVersion) throw new Error('Session changed.');
      }
      if (rotation !== before) return apiFetch(url, options, false);
    }
    if (res.status === 401 || (res.status === 403 && url === '/api/admin/bootstrap')) {
      const reason = res.status === 401 ? 'Session expired. Please sign in again.' : 'Studio access denied. Check the site URL.';
      showLogin(reason);
      throw new Error(reason);
    }
    if (!res.ok) {
      const txt = await res.text();
      throw new Error(txt.slice(0, 220) || `Request failed (${res.status})`);
    }
    const data = await res.json();
    if (version !== sessionVersion) throw new Error('Session changed.');
    return data;
  }

  function showLogin(reason = '') {
    dismissToast();
    sessionVersion++;
    $('translation-review').close();
    state.projects = [];
    state.messages = [];
    state.settings = null;
    state.screens = [];
    $('project-form').reset();
    $('settings-form').reset();
    for (const id of ['messages-list', 'screens-list', 'project-list', 'project-picker']) $(id).replaceChildren();
    history.replaceState(null, '');
    state.activeProjectId = null;
    $('session-view').hidden = true;
    $('studio-view').hidden = true;
    $('login-view').hidden = false;
    $('logout-btn').hidden = true;
    $('user-badge').hidden = true;
    $('user-badge').textContent = '';
    $('login-error').textContent = reason;
    if (!initialLoad || reason) $('login-form').elements.email.focus();
  }

  async function signOut() {
    $('logout-btn').disabled = $('reset-btn').disabled = true;
    sessionVersion++;
    try {
      await refreshing?.catch(() => {});
      const res = await request('/api/admin/logout', { method: 'POST' });
      if (!res.ok) throw new Error('Sign out failed. Please try again.');
      const { revoked } = await res.json();
      showLogin();
      notify(revoked ? 'Signed out.' : 'Signed out here. Could not confirm remote sign-out.', !revoked);
    } catch (err) {
      notify(err.message, true);
    } finally {
      $('logout-btn').disabled = $('reset-btn').disabled = false;
    }
  }

  async function uploadAsset(file, folder) {
    const params = new URLSearchParams({ filename: file.name, folder });
    const data = await apiFetch(`/api/admin/upload?${params.toString()}`, {
      method: 'POST',
      headers: { 'Content-Type': file.type || 'application/octet-stream' },
      body: file,
    });
    return data.url;
  }

  // ---------- Bootstrap ----------
  async function loadStudio() {
    const data = await apiFetch('/api/admin/bootstrap');
    state.settings = data.settings;
    state.projects = data.projects || [];
    state.messages = data.messages || [];
    state.builtinImages = data.builtin_images || [];

    renderSettings();
    renderMessages();

    if (state.projects.length) {
      const target = state.projects.find(p => p.id === state.activeProjectId) || state.projects[0];
      openProject(target);
    } else {
      openNewProject();
    }
    $('login-view').hidden = true;
    $('session-view').hidden = true;
    $('studio-view').hidden = false;
    $('logout-btn').hidden = false;
    $('user-badge').textContent = data.user?.email || 'Admin';
    $('user-badge').hidden = false;
  }

  // ---------- Tabs ----------
  document.querySelectorAll('.tab-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      const tab = btn.dataset.tab;
      history.replaceState({ ...history.state, tab }, '');
      document.querySelectorAll('.tab-btn').forEach(b => b.setAttribute('aria-pressed', String(b === btn)));
      document.querySelectorAll('.tab-panel').forEach(p => { p.hidden = p.id !== `tab-${tab}`; });
    });
  });

  // ---------- Projects ----------
  const order = $('project-form').elements.sort_order;
  function setPosition(position) {
    const total = state.projects.length + (state.activeProjectId ? 0 : 1);
    order.replaceChildren();
    for (let i = 1; i <= total; i++) {
      order.add(new Option(`#${i} of ${total}`, String(i)));
    }
    order.value = String(position);
    $('order-hint').textContent = '';
  }

  order.onchange = () => {
    const from = state.projects.find(p => p.id === state.activeProjectId)?.sort_order ?? state.projects.length + 1;
    const to = Number(order.value);
    const target = state.projects.find(p => p.sort_order === to);
    const step = Math.sign(from - to);
    const count = Math.abs(from - to);
    $('order-hint').textContent = !target || !step ? '' :
      `${target.title_en} will move to #${to + step}.` +
      (count > 1 ? ` ${count - 1} more will shift ${step > 0 ? 'down' : 'up'}.` : '');
  };

  const picker = $('project-picker');
  picker.onchange = () => {
    const selected = state.projects.find(p => p.id === picker.value);
    if (selected) openProject(selected);
  };

  function renderProjectList() {
    const list = $('project-list');
    history.replaceState({ ...history.state, project: state.activeProjectId }, '');
    picker.replaceChildren();
    if (!state.activeProjectId) {
      const placeholder = new Option('New project', '');
      placeholder.disabled = true;
      picker.add(placeholder);
    }
    picker.disabled = !state.projects.length;
    $('projects-count').textContent = String(state.projects.length);
    list.replaceChildren();

    state.projects.forEach((p) => {
      const status = !p.published ? ' · Draft' : p.featured ? ' · Featured' : '';
      picker.add(new Option(`#${p.sort_order}  ${p.title_en}${status}`, p.id));
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'proj-item' + (p.id === state.activeProjectId ? ' is-active' : '');
      const title = document.createElement('strong');
      title.textContent = p.title_en;
      const meta = document.createElement('div');
      meta.className = 'proj-meta';
      const ord = document.createElement('span');
      ord.className = 'proj-pill';
      ord.textContent = `#${p.sort_order}`;
      meta.append(ord);
      if (p.featured) {
        const f = document.createElement('span');
        f.className = 'proj-pill proj-pill--feat';
        f.textContent = 'Featured';
        meta.append(f);
      }
      if (!p.published) {
        const d = document.createElement('span');
        d.className = 'proj-pill proj-pill--draft';
        d.textContent = 'Draft';
        meta.append(d);
      }
      btn.append(title, meta);
      btn.onclick = () => openProject(p);
      list.append(btn);
    });
    picker.value = state.activeProjectId ?? '';
  }

  function openProject(p) {
    state.activeProjectId = p.id;
    state.screens = structuredClone(p.screens || []);
    const form = $('project-form');
    $('editor-mode-label').textContent = 'Edit Project';
    $('editor-heading').textContent = p.title_en;
    $('delete-project-btn').hidden = false;
    $('preview-project-link').hidden = false;
    $('preview-project-link').href = `/projects/${p.slug}/`;

    const set = (name, val) => { if (form.elements[name]) form.elements[name].value = val ?? ''; };
    set('slug', p.slug);
    setPosition(p.sort_order);
    set('stack', (p.stack || []).join(', '));
    set('accent_bg', p.accent_bg || '#1c2433');
    set('repo_url', p.repo_url || '');
    set('live_url', p.live_url || '');
    form.elements.featured.checked = Boolean(p.featured);
    form.elements.published.checked = Boolean(p.published);

    set('title_en', p.title_en);
    set('category_en', p.category_en);
    set('status_en', p.status_en || '');
    set('role_en', p.role_en || '');
    set('period_en', p.period_en || '');
    set('description_en', p.description_en);
    set('contribution_en', p.contribution_en || '');
    set('body_en', p.body_en || '');

    set('title_id', p.title_id);
    set('category_id', p.category_id);
    set('status_id', p.status_id || '');
    set('role_id', p.role_id || '');
    set('period_id', p.period_id || '');
    set('description_id', p.description_id);
    set('contribution_id', p.contribution_id || '');
    set('body_id', p.body_id || '');

    renderScreens();
    renderProjectList();
    translations.reset(form);
  }

  function openNewProject() {
    state.activeProjectId = null;
    state.screens = [];
    const form = $('project-form');
    form.reset();
    setPosition(state.projects.length + 1);
    form.elements.accent_bg.value = '#1c2433';
    form.elements.published.checked = true;
    $('editor-mode-label').textContent = 'Create New Project';
    $('editor-heading').textContent = 'Untitled Project';
    $('delete-project-btn').hidden = true;
    $('preview-project-link').hidden = true;
    renderScreens();
    renderProjectList();
    translations.reset(form);
  }

  function renderScreens() {
    const wrap = $('screens-list');
    wrap.replaceChildren();
    if (!state.screens.length) {
      const empty = document.createElement('p');
      empty.className = 'studio-sub';
      empty.textContent = 'No screenshots yet. Click "+ Add Screen" to attach or upload project visuals.';
      wrap.append(empty);
      return;
    }

    state.screens.forEach((shot, idx) => {
      const card = document.createElement('div');
      card.className = 'screen-card';

      const head = document.createElement('div');
      head.className = 'screen-card-head';
      const title = document.createElement('strong');
      title.textContent = `Screen ${idx + 1}`;
      const btns = document.createElement('div');
      btns.className = 'editor-bar-actions';

      const rmBtn = document.createElement('button');
      rmBtn.type = 'button';
      rmBtn.className = 'button button--danger studio-sm-btn';
      rmBtn.textContent = 'Remove';
      rmBtn.onclick = () => {
        state.screens.splice(idx, 1);
        renderScreens();
        translations.update($('project-form'));
      };
      btns.append(rmBtn);
      head.append(title, btns);
      card.append(head);

      if (shot.url) {
        const img = document.createElement('img');
        img.className = 'screen-thumb';
        img.src = shot.url;
        img.alt = shot.title_en || '';
        card.append(img);
      }

      const grid = document.createElement('div');
      grid.className = 'editor-grid';

      // URL + Upload
      const urlField = document.createElement('div');
      urlField.className = 'field';
      urlField.innerHTML = `<span class="field-label">Image URL or Upload</span>`;
      const row = document.createElement('div');
      row.className = 'upload-row';
      const urlInput = document.createElement('input');
      urlInput.className = 'field-control';
      urlInput.type = 'text';
      urlInput.setAttribute('aria-label', `Screen ${idx + 1} image URL`);
      urlInput.value = shot.url || '';
      urlInput.placeholder = '/images/... or https://...';
      urlInput.oninput = () => { shot.url = urlInput.value.trim(); shot.sm_url = shot.url; };

      const upLabel = document.createElement('label');
      upLabel.className = 'button button--outline studio-sm-btn upload-trigger';
      upLabel.textContent = 'Upload';
      const fileIn = document.createElement('input');
      fileIn.type = 'file';
      fileIn.accept = 'image/webp,image/png,image/jpeg,image/avif';
      fileIn.hidden = true;
      fileIn.onchange = async () => {
        const file = fileIn.files?.[0];
        if (!file) return;
        upLabel.textContent = '...';
        try {
          const url = await uploadAsset(file, 'screens');
          shot.url = url;
          shot.sm_url = url;
          notify('Media uploaded.');
          renderScreens();
        } catch (err) {
          notify(err.message, true);
          upLabel.textContent = 'Upload';
        }
      };
      upLabel.append(fileIn);
      row.append(urlInput, upLabel);
      urlField.append(row);

      // Device select
      const devField = document.createElement('label');
      devField.className = 'field';
      devField.innerHTML = `<span class="field-label">Device Frame</span>`;
      const devSel = document.createElement('select');
      devSel.className = 'field-control';
      for (const opt of ['desktop', 'phone', 'tablet']) {
        devSel.add(new Option(opt, opt, shot.device === opt, shot.device === opt));
      }
      devSel.onchange = () => { shot.device = devSel.value; };
      devField.append(devSel);

      grid.append(urlField, devField);

      const textField = (labelText, key) => {
        const l = document.createElement('label');
        l.className = 'field';
        const s = document.createElement('span');
        s.className = 'field-label';
        s.textContent = labelText;
        const inp = document.createElement('input');
        inp.className = 'field-control';
        inp.type = 'text';
        inp.name = 'screen_' + idx + '_' + key;
        inp.value = shot[key] || '';
        inp.oninput = () => { shot[key] = inp.value; };
        l.append(s, inp);
        return l;
      };

      grid.append(
        textField('Title (EN)', 'title_en'),
        textField('Title (ID)', 'title_id'),
        textField('Caption (EN)', 'caption_en'),
        textField('Caption (ID)', 'caption_id'),
        textField('Alt Text (EN)', 'alt_en'),
        textField('Alt Text (ID)', 'alt_id'),
      );

      card.append(grid);
      wrap.append(card);
    });
  }

  $('new-project-btn').onclick = openNewProject;
  $('add-screen-btn').onclick = () => {
    state.screens.push({
      id: `shot-${Date.now()}`,
      url: state.builtinImages[0] || '',
      sm_url: '',
      device: 'desktop',
      title_en: '',
      title_id: '',
      alt_en: '',
      alt_id: '',
      caption_en: '',
      caption_id: '',
    });
    renderScreens();
  };

  $('project-form').onsubmit = async (e) => {
    e.preventDefault();
    const form = e.currentTarget;
    if (!translations.reviewed(form)) return;
    const saveBtn = $('save-project-btn');
    saveBtn.disabled = true;

    const str = (n) => form.elements[n].value.trim();
    const opt = (n) => { const v = str(n); return v ? v : null; };
    const payload = {
      slug: str('slug').toLowerCase(),
      sort_order: Number(order.value),
      featured: form.elements.featured.checked,
      published: form.elements.published.checked,
      accent_bg: str('accent_bg') || '#1c2433',
      stack: str('stack').split(',').map(s => s.trim()).filter(Boolean),
      repo_url: opt('repo_url'),
      live_url: opt('live_url'),
      title_en: str('title_en'),
      title_id: str('title_id'),
      category_en: str('category_en'),
      category_id: str('category_id'),
      status_en: opt('status_en'),
      status_id: opt('status_id'),
      role_en: opt('role_en'),
      role_id: opt('role_id'),
      period_en: opt('period_en'),
      period_id: opt('period_id'),
      description_en: str('description_en'),
      description_id: str('description_id'),
      contribution_en: opt('contribution_en'),
      contribution_id: opt('contribution_id'),
      body_en: str('body_en'),
      body_id: str('body_id'),
      screens: state.screens.filter(s => s.url && s.url.trim()),
    };

    try {
      const saved = state.activeProjectId
        ? await apiFetch(`/api/admin/projects/${state.activeProjectId}`, {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(payload),
          })
        : await apiFetch('/api/admin/projects', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(payload),
          });

      state.activeProjectId = saved.id;
      notify(saved.published ? 'Project saved and live.' : 'Draft saved.');
      await loadStudio();
    } catch (err) {
      notify(err.message, true);
    } finally {
      saveBtn.disabled = false;
    }
  };

  $('delete-project-btn').onclick = async () => {
    if (!state.activeProjectId) return;
    if (!confirm('Permanently delete this project?')) return;
    try {
      await apiFetch(`/api/admin/projects/${state.activeProjectId}`, { method: 'DELETE' });
      state.activeProjectId = null;
      notify('Project deleted.');
      await loadStudio();
    } catch (err) {
      notify(err.message, true);
    }
  };

  // ---------- Site Settings ----------
  function renderSettings() {
    const s = state.settings;
    if (!s) return;
    const form = $('settings-form');
    for (const key of [
      'site_name', 'brand_mark', 'location', 'timezone', 'email', 'cta_href',
      'github_url', 'linkedin_url', 'instagram_url', 'portrait_url', 'cv_url',
      'role_en', 'role_id', 'lead_en', 'lead_id', 'cta_label_en', 'cta_label_id',
      'bio_en', 'bio_id', 'interests_en', 'interests_id',
      'contact_heading_en', 'contact_heading_id', 'contact_copy_en', 'contact_copy_id',
    ]) {
      if (form.elements[key]) form.elements[key].value = s[key] || '';
    }
    form.elements.web_skills.value = (s.web_skills || []).join(', ');
    form.elements.other_skills.value = (s.other_skills || []).join(', ');
    translations.reset(form);
  }

  document.querySelectorAll('input[data-upload-target]').forEach((fileInput) => {
    fileInput.addEventListener('change', async () => {
      const file = fileInput.files?.[0];
      if (!file) return;
      const targetName = fileInput.dataset.uploadTarget;
      const folder = fileInput.dataset.uploadFolder || 'profile';
      try {
        notify('Uploading file...');
        const url = await uploadAsset(file, folder);
        $('settings-form').elements[targetName].value = url;
        notify('Upload complete. Click Save Settings to apply.');
      } catch (err) {
        notify(err.message, true);
      } finally {
        fileInput.value = '';
      }
    });
  });

  $('settings-form').onsubmit = async (e) => {
    e.preventDefault();
    const form = e.currentTarget;
    if (!translations.reviewed(form)) return;
    const btn = $('save-settings-btn');
    btn.disabled = true;

    const payload = { id: 'main' };
    for (const key of [
      'site_name', 'brand_mark', 'location', 'timezone', 'email', 'cta_href',
      'github_url', 'linkedin_url', 'instagram_url', 'portrait_url', 'cv_url',
      'role_en', 'role_id', 'lead_en', 'lead_id', 'cta_label_en', 'cta_label_id',
      'bio_en', 'bio_id', 'interests_en', 'interests_id',
      'contact_heading_en', 'contact_heading_id', 'contact_copy_en', 'contact_copy_id',
    ]) {
      payload[key] = form.elements[key].value.trim();
    }
    payload.web_skills = form.elements.web_skills.value.split(',').map(v => v.trim()).filter(Boolean);
    payload.other_skills = form.elements.other_skills.value.split(',').map(v => v.trim()).filter(Boolean);

    try {
      state.settings = await apiFetch('/api/admin/settings', {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload),
      });
      translations.reset(form);
      notify('Site settings saved.');
    } catch (err) {
      notify(err.message, true);
    } finally {
      btn.disabled = false;
    }
  };

  // ---------- Inbox Messages ----------
  function renderMessages() {
    const wrap = $('messages-list');
    const unread = state.messages.filter(m => !m.read).length;
    $('unread-count').textContent = String(unread);
    wrap.replaceChildren();

    if (!state.messages.length) {
      const empty = document.createElement('p');
      empty.className = 'studio-sub';
      empty.textContent = 'No messages yet. Inquiries submitted on your #contact section appear here instantly.';
      wrap.append(empty);
      return;
    }

    state.messages.forEach((m) => {
      const card = document.createElement('article');
      card.className = 'msg-card' + (m.read ? '' : ' is-unread');

      const head = document.createElement('div');
      head.className = 'msg-head';
      const left = document.createElement('div');
      const sender = document.createElement('div');
      sender.className = 'msg-sender';
      sender.textContent = `${m.name} · ${m.email}`;
      const meta = document.createElement('div');
      meta.className = 'msg-meta';
      const dateStr = new Date(m.created_at).toLocaleString();
      meta.textContent = `${m.topic} · ${dateStr}`;
      left.append(sender, meta);

      const pill = document.createElement('span');
      pill.className = 'proj-pill' + (m.read ? '' : ' proj-pill--feat');
      pill.textContent = m.read ? 'Read' : 'Unread';
      head.append(left, pill);

      const body = document.createElement('p');
      body.className = 'msg-body';
      body.textContent = m.message;

      const actions = document.createElement('div');
      actions.className = 'msg-actions';

      const reply = document.createElement('a');
      reply.className = 'button studio-sm-btn';
      reply.href = `mailto:${encodeURIComponent(m.email)}?subject=${encodeURIComponent('Re: ' + m.topic)}`;
      reply.textContent = 'Reply via Email';

      const toggleRead = document.createElement('button');
      toggleRead.type = 'button';
      toggleRead.className = 'button button--outline studio-sm-btn';
      toggleRead.textContent = m.read ? 'Mark Unread' : 'Mark Read';
      toggleRead.onclick = async () => {
        try {
          await apiFetch(`/api/admin/messages/${m.id}`, {
            method: 'PATCH',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ read: !m.read }),
          });
          m.read = !m.read;
          renderMessages();
        } catch (err) {
          notify(err.message, true);
        }
      };

      const delBtn = document.createElement('button');
      delBtn.type = 'button';
      delBtn.className = 'button button--danger studio-sm-btn';
      delBtn.textContent = 'Delete';
      delBtn.onclick = async () => {
        if (!confirm('Delete this message?')) return;
        try {
          await apiFetch(`/api/admin/messages/${m.id}`, { method: 'DELETE' });
          state.messages = state.messages.filter(x => x.id !== m.id);
          renderMessages();
          notify('Message deleted.');
        } catch (err) {
          notify(err.message, true);
        }
      };

      actions.append(reply, toggleRead, delBtn);
      card.append(head, body, actions);
      wrap.append(card);
    });
  }

  $('refresh-inbox-btn').onclick = () => loadStudio().then(() => notify('Inbox refreshed.')).catch(e => notify(e.message, true));

  // ---------- Auth ----------
  const login = $('login-form');
  const submit = login.querySelector('button[type="submit"]');

  async function enterStudio(signedIn = false) {
    $('login-view').hidden = true;
    $('session-view').hidden = false;
    $('session-recovery').hidden = true;
    const progress = $('session-view').querySelector('progress');
    progress.hidden = false;
    $('session-heading').textContent = signedIn ? 'Loading Studio…' : 'Restoring session…';
    $('session-heading').focus();
    const version = sessionVersion;
    try {
      const tabs = [...document.querySelectorAll('.tab-btn')];
      const tab = tabs.find(b => b.dataset.tab === history.state?.tab) || tabs[0];
      state.activeProjectId = history.state?.project ?? null;
      await loadStudio();
      tab.click();
      tab.focus({ preventScroll: true });
      if (signedIn) notify('Signed in successfully.');
    } catch (err) {
      if (version !== sessionVersion) return; // an explicit authentication rejection already showed sign-in
      progress.hidden = true;
      $('session-heading').textContent = 'Studio couldn’t load';
      $('session-recovery').hidden = false;
      $('session-error').textContent = err.message;
      $('retry-btn').focus();
    }
  }

  login.oninput = () => { $('login-error').textContent = ''; };
  login.onsubmit = async (e) => {
    e.preventDefault();
    if (submit.disabled) return;
    $('login-error').textContent = '';
    dismissToast();
    submit.disabled = true;
    submit.textContent = 'Signing in…';
    login.setAttribute('aria-busy', 'true');
    try {
      await authenticate('login', {
        email: login.elements.email.value.trim(),
        password: login.elements.password.value,
      });

      login.reset();
      await enterStudio(true);
    } catch (err) {
      $('login-error').textContent = err.message;
      $('login-error').scrollIntoView({ block: 'nearest' });
    } finally {
      login.removeAttribute('aria-busy');
      submit.textContent = 'Sign In';
      submit.disabled = false;
    }
  };

  $('logout-btn').onclick = $('reset-btn').onclick = () => signOut();
  $('retry-btn').onclick = () => enterStudio(true);

  let initialLoad = true;
  enterStudio().finally(() => { initialLoad = false; });
})();
