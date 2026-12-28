(() => {
  const byId = id => document.getElementById(id);
  const editor = byId('editor'), login = byId('login'), workspace = byId('workspace');
  const page = byId('page'), language = byId('language'), notice = byId('notice');
  const save = editor.querySelector('[type=submit]');
  let key = '', active, revision, data, original, busy = false;

  const labels = {
    title:'Project title', description:'Description', role:'Role', lead:'Introduction', cta:'CTA label',
    destination:'CTA link (#proyek, #tentang, #kontak or HTTPS)', bio:'About me',
    interests:'Interests', contact:'Contact message', category:'Category', period:'Dates',
    contribution:'Contribution', status:'Status', body:'Project story (use ## for a heading)',
    file:'Screenshot', alt:'Alternative text', caption:'Caption'
  };
  function message(text, error = false) {
    notice.textContent = text;
    notice.dataset.error = error;
  }
  function changes() {
    if (!original) return {};
    return Object.fromEntries([...new FormData(editor)].filter(([k,v]) => v !== original[k]));
  }
  const dirty = () => Object.keys(changes()).length > 0;
  function preview() {
    const form = new FormData(editor);
    const home = active.page === 'home';
    const sample = document.querySelector('.sample');
    sample.querySelector('img').src = home ? '/images/shahzada-540.webp' : '/images/' + form.get('extra/screens/0/file') + '.webp';
    sample.querySelector('h3').textContent = home ? 'Shahzada Hartanto' : form.get('title');
    sample.querySelector('p').textContent = form.get(home ? 'extra/lead' : 'description');
    sample.querySelector('strong').textContent = form.get(home ? 'extra/cta' : 'extra/category');
    save.disabled = busy || !dirty();
  }
  function field(path, value, images) {
    if (typeof value !== 'string') return;
    const name = path.split('/').pop();
    const multiline = ['bio','description','contribution','caption','body','lead','contact','alt'].includes(name);
    const label = document.createElement('label');
    label.textContent = name === 'title' && path !== name ? 'Screen title' : labels[name];
    const input = document.createElement(name === 'file' ? 'select' : multiline ? 'textarea' : 'input');
    input.name = path;
    input.required = true;
    if (name === 'file') {
      for (const item of images) input.add(new Option(item,item,item===value,item===value));
    } else {
      input.defaultValue = value;
      input.maxLength = ({cta:32,body:5000,contribution:1800,title:80,destination:512,
        role:110,category:110,status:110,period:110,bio:600,contact:600,interests:600,lead:600})[name] || 500;
    }
    label.append(input);
    byId('fields').append(label);
  }
  function render(payload) {
    data = payload.document;
    revision = payload.revision;
    login.hidden = true;
    workspace.hidden = byId('logout').hidden = false;
    byId('fields').replaceChildren();
    const home = active.page === 'home';
    byId('mode').textContent = payload.local ? 'Local mode · Save rebuilds the website on this computer.' : 'Live mode · Save commits to main and triggers your connected deployment.';
    byId('visit').href = (active.lang === 'id' ? '/id/' : '/') + (home ? '' : 'projects/' + active.page + '/');
    if (!home) field('title', data.title);
    field('description', data.description);
    const keys = home ? ['role','lead','cta','destination','bio','interests','contact'] : ['category','status','role','period','contribution'];
    for (const name of keys) field('extra/'+name, data.extra[name]);
    if (!home) field('body', data.body);
    data.extra.screens?.forEach((shot,i) => {
      const title = document.createElement('h3');
      title.textContent = 'Screen ' + (i+1);
      byId('fields').append(title);
      for (const name of ['file','title','alt','caption']) field('extra/screens/'+i+'/'+name,shot[name],payload.images);
    });
    original = Object.fromEntries(new FormData(editor));
    preview();
  }
  function restore() {
    if (active) { page.value = active.page; language.value = active.lang; }
  }
  async function request(write = false) {
    if (busy) return;
    if (!write && dirty() && !confirm('Discard unsaved changes?')) return restore();
    busy = true;
    const doc = {page:page.value, lang:language.value};
    const patch = write ? {changes:changes(),revision} : {};
    editor.inert = page.disabled = language.disabled = login.inert = true;
    message(write ? 'Saving…' : 'Opening…');
    try {
      const response = await fetch('/api/editor', {
        method:'POST', headers:{'Content-Type':'application/json',Authorization:'Bearer '+key},
        body:JSON.stringify({...doc,...patch}), redirect:'error'
      });
      if (!response.ok) {
        if ([401,409,422,502,503].includes(response.status)) throw new Error((await response.text()).slice(0,150));
        throw new Error('Editor unavailable. Start the Rust server to manage content.');
      }
      const payload = await response.json();
      active = doc;
      render(payload);
      message(write ? (payload.local ? 'Saved and rebuilt locally.' : 'Saved to GitHub. Deployment pending.') : '');
      if (write) window.scrollTo(0,0);
    } catch (error) {
      restore();
      message(error.message, true);
      window.scrollTo(0,0);
    } finally {
      editor.inert = page.disabled = language.disabled = login.inert = busy = false;
      save.disabled = !dirty();
    }
  }
  login.onsubmit = e => {
    e.preventDefault();
    key = login.elements.key.value.trim();
    login.reset();
    request();
  };
  byId('logout').onclick = () => { if (!busy) location.reload(); };
  language.onchange = page.onchange = () => request();
  editor.oninput = preview;
  editor.onreset = () => setTimeout(preview,0);
  editor.onsubmit = e => { e.preventDefault(); if (dirty()) request(true); };
  window.addEventListener('beforeunload', e => {
    if (dirty()) { e.preventDefault(); e.returnValue = true; }
  });
})();
