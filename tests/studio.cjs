const { chromium } = require('playwright-core'),
  http = require('node:http'),
  assert = require('node:assert/strict'),
  { spawn } = require('node:child_process');
const user = { id: 'fixture', email: 'editor@example.com' };
const projects = ['Crow Islands', 'Crow Ticketing', 'Campus Track', 'Ruang Fasilkom', 'Genshin Store'].map(
  (title_en, i) => ({
    id: '00000000-0000-0000-0000-00000000000' + i,
    slug: 'demo-' + i,
    title_en,
    title_id: title_en,
    sort_order: i + 1,
    published: true,
    featured: i < 2,
    category_en: 'Web',
    category_id: 'Web',
    description_en: 'Demo',
    description_id: 'Demo',
  }),
);
let auth = 200,
  refresh = 200,
  rotations = 0,
  writes = 0,
  ordering;
const mock = http.createServer(async (req, res) => {
  const u = new URL(req.url, 'http://localhost');
  const send = (json, status = 200) => {
    res.writeHead(status, { 'content-type': 'application/json' });
    res.end(JSON.stringify(json));
  };
  if (u.pathname === '/auth/v1/user') return send(user, auth);
  if (u.pathname === '/auth/v1/token') {
    const rotate = u.searchParams.get('grant_type') === 'refresh_token';
    if (rotate) {
      rotations++;
      if (refresh === 200) auth = 200;
    }
    return send(
      { user, access_token: 'demo', refresh_token: 'refresh-demo', expires_in: 60 },
      rotate ? refresh : 200,
    );
  }
  if (u.pathname === '/rest/v1/projects') {
    if (req.method === 'PATCH') {
      const data = [];
      for await (const chunk of req) data.push(chunk);
      const payload = JSON.parse(Buffer.concat(data));
      const idx = projects.findIndex((x) => 'eq.' + x.id === u.searchParams.get('id'));
      const [moved] = projects.splice(idx, 1);
      projects.splice(payload.sort_order - 1, 0, moved);
      projects.forEach((row, i) => (row.sort_order = i + 1));
      writes++;
      return send([moved]);
    }
    ordering = u.searchParams.get('order');
    return send(projects);
  }
  return send([]);
});
(async () => {
  await new Promise((r) => mock.listen(0, '127.0.0.1', r));
  const url = 'http://127.0.0.1:' + mock.address().port;
  const server = spawn(
    process.platform === 'win32' ? 'target/debug/app.exe' : 'target/debug/app',
    ['--local'],
    {
      env: {
        ...process.env,
        VERCEL_ENV: 'development',
        SITE_URL: 'http://127.0.0.1:8090',
        SUPABASE_URL: url,
        SUPABASE_PUBLISHABLE_KEY: 'fixture',
        ADMIN_EMAIL: user.email,
      },
      windowsHide: true,
    },
  );
  let browser;
  try {
    await new Promise((resolve, reject) => {
      server.stdout.once('data', resolve);
      server.once('exit', () => reject(Error('server exited')));
    });
    browser = await chromium.launch({ channel: 'chrome' });
    const p = await browser.newPage({
      viewport: { width: 334, height: 752 },
      isMobile: true,
      hasTouch: true,
    });
    p.setDefaultTimeout(5000);
    const issues = [];
    p.on('pageerror', (e) => issues.push(e.message));
    const queries = [];
    let quota = false;
    await p.route('https://api.mymemory.translated.net/**', async (route) => {
      const req = route.request();
      const params = new URL(req.url()).searchParams;
      const segment = params.get('q');
      assert.equal(params.get('mt'), segment === 'Search by project name' && queries.length === 1 ? '1' : '0');
      assert(Buffer.byteLength(segment) <= 500);
      assert(!req.headers().cookie && !req.headers().authorization && !req.headers().referer);
      queries.push(segment);
      if (process.env.LIVE_TRANSLATION === 'yes' && segment === 'Search by project name')
        return route.continue();
      return route.fulfill({
        json: quota
          ? { responseStatus: 429, quotaFinished: true }
          : { responseStatus: 200, responseData: { translatedText: 'ID ' + segment },
              matches: [{ segment: segment === 'Search by project name' ? 'Search by name' : segment,
                          translation: 'ID ' + segment }] },
      });
    });
    await p.goto('http://127.0.0.1:8090/admin/');
    await p.fill('#login-form [name=email]', user.email);
    await p.fill('#login-form [name=password]', 'local-test');
    const response = p.waitForResponse((r) => r.url().endsWith('/login'));
    await p.click('#login-form button');
    await p.waitForSelector('#studio-view');
    assert.deepEqual(await (await response).json(), { ok: true });
    const [cookie] = await p.context().cookies();
    assert.equal(cookie.httpOnly, true);
    assert.equal(cookie.sameSite, 'Strict');
    assert.equal(cookie.path, '/api/admin');
    assert(await p.evaluate(() => !sessionStorage.length && !localStorage.length && !document.cookie));
    await p.click('#new-project-btn');
    await p.fill('[name=title_en]', 'Studio Z');
    await p.fill('[name=description_en]', 'Search by project name');
    await p.click('#project-form [data-translate]');
    assert.equal(queries.length, 0);
    assert.equal(await p.locator('.translation-row input').first().isChecked(), false);
    await p.click('#translation-run');
    await p.waitForSelector('#translation-status:has-text("without a match")', { timeout: 30000 });
    assert(await p.isHidden('#translation-apply'));
    await p.check('#translation-machine');
    await p.click('#translation-run');
    await p.waitForSelector('#translation-apply', { timeout: 30000 });
    assert.equal(await p.inputValue('[name=description_id]'), '');
    assert.deepEqual(queries, ['Search by project name', 'Search by project name']);
    if (process.env.LIVE_TRANSLATION === 'yes')
      console.log('EN-ID', await p.locator('.translation-row textarea:visible').inputValue());
    for (const width of [320, 334, 390, 768, 1440]) {
      await p.setViewportSize({ width, height: 700 });
      assert(
        await p.evaluate(() =>
          [
            document.documentElement,
            document.querySelector('dialog'),
            document.querySelector('#translation-list'),
          ].every((el) => el.scrollWidth <= el.clientWidth + 1),
        ),
      );
    }
    await p.click('#translation-apply');
    assert((await p.inputValue('[name=description_id]')).length > 0);
    assert.equal(await p.inputValue('[name=title_id]'), 'Studio Z');
    assert.equal(writes, 0);
    await p.fill('[name=description_en]', 'Changed');
    assert(
      await p
        .locator('[name=description_id]')
        .evaluate((el) => el.closest('label').classList.contains('needs-review')),
    );
    quota = true;
    await p.click('#project-form [data-translate]');
    await p.click('#translation-run');
    await p.waitForSelector('#translation-status:has-text("Daily limit")');
    await p.keyboard.press('Escape');
    quota = false;
    await p.click('[data-tab=settings]');
    await p.fill('[name=lead_en]', 'Hello world');
    await p.click('#settings-form [data-translate]');
    await p.click('#translation-run');
    await p.click('#translation-apply');
    assert.equal(await p.inputValue('[name=lead_id]'), 'ID Hello world');
    await p.click('[data-tab=projects]');
    await p.setViewportSize({ width: 334, height: 752 });
    assert(ordering.startsWith('sort_order.asc'));
    await p.selectOption('#project-picker', projects[3].id);
    await p.selectOption('[name=sort_order]', '3');
    assert.match(await p.innerText('#order-hint'), /Campus Track will move to #4/);
    await p.click('#add-screen-btn');
    await p.fill('[name=screen_0_caption_en]', '## Screens\n' + 'screenshot '.repeat(60));
    await p.click('#project-form [data-translate]');
    await p.click('#translation-run');
    await p.click('#translation-apply');
    assert.match(await p.inputValue('[name=screen_0_caption_id]'), /ID Screens/);
    await p.click('#save-project-btn');
    await p.waitForFunction(() =>
      document.querySelector('#project-picker option:nth-child(3)').textContent.includes('Ruang'),
    );
    assert.equal(writes, 1);
    await p.reload();
    await p.waitForSelector('#studio-view');
    assert.equal(await p.inputValue('[name=sort_order]'), '3');
    assert.equal(await p.inputValue('[name=title_en]'), 'Ruang Fasilkom');
    auth = 503;
    await p.reload();
    await p.waitForSelector('#retry-btn');
    assert.equal(rotations, 0);
    auth = 401;
    refresh = 429;
    await p.click('#retry-btn');
    await p.waitForSelector('#retry-btn');
    assert.equal(rotations, 1);
    refresh = 200;
    await p.click('#retry-btn');
    await p.waitForSelector('#studio-view');
    assert.equal(rotations, 2);
    auth = 401;
    refresh = 400;
    await p.reload();
    await p.waitForSelector('#login-error:not(:empty)');
    assert.match(await p.innerText('#login-error'), /expired/);
    auth = 200;
    refresh = 200;
    await p.fill('#login-form [name=email]', user.email);
    await p.fill('#login-form [name=password]', 'local-test');
    await p.click('#login-form button');
    await p.waitForSelector('#studio-view');
    await p.click('#logout-btn');
    await p.waitForSelector('#login-form');
    assert.deepEqual(await p.context().cookies(), []);
    await p.reload();
    await p.waitForSelector('#login-form');
    assert.deepEqual(issues, []);
    console.log(
      'Studio passed: cookie login, review, quota, layout, screenshots, ordering, refresh, expiry, logout',
    );
  } finally {
    server.kill();
    mock.close();
    if (browser) await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
