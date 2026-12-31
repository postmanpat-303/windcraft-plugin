// From the repo root, set NODE_PATH to lab/node_modules, then run
// node tools/workshop-drafts/setup/demo/capture.cjs <release.zip> [output-folder]
// All three images come from one temporary offline browser session.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {createHash} = require('node:crypto');
const {unzipSync, strFromU8} = require('fflate');
const {chromium} = require('playwright');

const repo = path.resolve(__dirname, '../../../..');
const sample = path.join(repo, 'examples/vanes/WV1-SMILEY/Workshop.txt');
const out = path.resolve(process.argv[3] || path.join(repo, 'gallery/drafts'));
const fixture = fs.readFileSync(path.join(__dirname, 'example.html'), 'utf8');
const url = 'https://workshop.solidcraft.io/publish';
const viewport = {width: 1100, height: 870};
const fields = ['name', 'summary', 'description', 'tags'];

async function capture(context) {
  const unexpected = [];
  await context.route('**/*', route => {
    const request = route.request();
    if (request.url() === url && request.isNavigationRequest() && request.method() === 'GET') {
      return route.fulfill({contentType: 'text/html; charset=utf-8', body: fixture});
    }
    unexpected.push(request.url());
    return route.abort();
  });
  const page = await context.newPage();
  page.setDefaultTimeout(8000);
  page.on('pageerror', error => unexpected.push(error.message));
  const el = selector => page.locator(selector);
  const launch = el('[data-windcraft-share] .bar button');
  const photos = {};
  const snapshot = async (name, clip) => {
    await page.evaluate(() => document.fonts.ready);
    await page.mouse.move(1, 1);
    photos[name] = await page.screenshot({clip, caret: 'hide'});
    assert.equal(photos[name].readUInt32BE(16), viewport.width);
    assert.equal(photos[name].readUInt32BE(20), viewport.height);
  };
  const formState = () => page.evaluate(() => ({
    files: Array.from(document.querySelectorAll('input[type=file]'), f => f.files.length),
    checked: document.querySelector('#pub-rights').checked,
    disabled: document.querySelector('#submit').disabled,
    submits: window.submits
  }));
  const values = () => Promise.all(fields.map(k => el('#pub-' + k).inputValue()));
  await page.goto(url);
  await launch.waitFor();
  await page.evaluate(() => {
    window.edits = [];
    window.submits = 0;
    document.addEventListener('change', e => window.edits.push(e.target.id));
    document.addEventListener('submit', e => { e.preventDefault(); window.submits++; });
  });
  assert.equal(await launch.textContent(), 'Share a WindCraft vane');
  const before = await formState();
  assert.deepEqual(before, {files: [0, 0, 0], checked: false, disabled: true, submits: 0});
  const blank = await values();
  assert.deepEqual(blank, ['', '', '', '']);
  const form = await el('form').boundingBox();
  assert(form.y + form.height <= viewport.height, 'Form is clipped');
  await page.keyboard.press('Tab');
  assert(await launch.evaluate(e => e.matches(':focus-visible')));
  await snapshot('1-open');

  // Capture the two working columns, including the actual Fill button, in one crop.
  await page.setViewportSize({width: 1200, height: 1280});
  await launch.click();
  const chooser = page.waitForEvent('filechooser');
  await el('#drop').click();
  await (await chooser).setFiles(sample);
  await el('#fileNote').filter({hasText: 'Vane code loaded'}).waitFor();
  assert.equal(await el('#code').inputValue(), 'WV1-SMILEY');
  await el('#tile').evaluate(img => img.decode());
  await el('#format').click();
  const preview = await Promise.all(fields.map(k => el('#view-' + k).textContent()));
  assert.equal(preview[0], 'WindCraft · Acid Smiley · Tail vane');
  assert(preview.every(Boolean) && preview[2].includes('WV1-SMILEY'));
  await el('#format').click();
  await el('#view-tags').focus();
  await page.keyboard.press('Tab');
  assert(await el('#fill').evaluate(e => e.matches(':focus-visible') && !e.disabled));
  const dialog = await el('dialog').boundingBox();
  const source = await el('.source').boundingBox();
  const result = await el('.result').boundingBox();
  const clip = {x: Math.round(dialog.x), y: Math.round(source.y - 6), ...viewport};
  assert(Math.max(source.y + source.height, result.y + result.height) <= clip.y + clip.height);
  assert.deepEqual(await values(), blank);
  await snapshot('2-review', clip);

  await el('#fill').click();
  await el('dialog').waitFor({state: 'hidden'});
  await page.setViewportSize(viewport);
  assert.equal(await launch.textContent(), 'Review WindCraft draft');
  assert(await launch.evaluate(e => e.matches(':focus-visible')));
  assert.deepEqual(await values(), preview);
  assert.deepEqual(await page.evaluate(() => window.edits), fields.map(k => 'pub-' + k));
  assert.deepEqual(await formState(), before);
  assert.deepEqual(await el('form').boundingBox(), form);
  await snapshot('3-filled');
  await launch.click();
  await el('#undo').click();
  await el('#alert').filter({hasText: 'restored'}).waitFor();
  assert.deepEqual(await values(), blank);
  assert.deepEqual(await formState(), before);
  assert.deepEqual(unexpected, []);
  fs.mkdirSync(out, {recursive: true});
  for (const [name, png] of Object.entries(photos)) fs.writeFileSync(path.join(out, name + '.png'), png);
  console.log('PASS: Acid Smiley preview, four matching fields, unchanged files and rights, no submit, undo, no extra requests or page errors.');
}

async function run() {
  assert(process.argv[2], 'Pass the published WindCraft-Workshop-drafts-1.1.0.zip as the first argument.');
  const zip = fs.readFileSync(process.argv[2]);
  // Only run the exact published extension. Extract its four known files outside the checkout.
  assert.equal(createHash('sha256').update(zip).digest('hex'),
    '4ac31c854f8b77155ba3faf8387e856d42002b764b06e570216e436f90c67ee6');
  const bundle = unzipSync(zip);
  assert.equal(JSON.parse(strFromU8(bundle['manifest.json'])).version, '1.1.0');
  const temp = fs.mkdtempSync(path.join(fs.realpathSync(os.tmpdir()), 'windcraft-demo-'));
  const files = ['manifest.json', 'open.js', 'windcraft.js', 'LICENSE'];
  let context;
  try {
    for (const file of files) {
      fs.writeFileSync(path.join(temp, file), bundle[file]);
    }
    context = await chromium.launchPersistentContext('', {
      channel: process.env.DRAFT_BROWSER || 'msedge', headless: true, offline: true,
      locale: 'en-GB', viewport, deviceScaleFactor: 1, timeout: 20000,
      args: ['--disable-lcd-text', '--disable-background-networking', '--disable-sync', '--host-resolver-rules=MAP * ~NOTFOUND',
        '--disable-extensions-except=' + temp, '--load-extension=' + temp]
    });
    await capture(context);
  } finally {
    await context?.close();
    assert.equal(fs.realpathSync(temp), temp);
    for (const file of files) fs.rmSync(path.join(temp, file), {force: true});
    fs.rmdirSync(temp);
  }
}

run().catch(error => { console.error(error); process.exitCode = 1; });
