import { readFileSync, writeFileSync, mkdirSync, readdirSync, statSync, copyFileSync, existsSync } from 'node:fs'
import { join, dirname, relative } from 'node:path'
import { fileURLToPath } from 'node:url'
import { execFileSync } from 'node:child_process'

const here = dirname(fileURLToPath(import.meta.url))
const root = join(here, '..')
const out = process.argv[2]
if (!out) {
  console.error('usage: node site/build.mjs <out-dir>')
  process.exit(2)
}
const BASE = 'https://apps-for-ai-agents.github.io/playset/'
const REPO = 'https://github.com/apps-for-ai-agents/playset'
const read = (p) => readFileSync(p, 'utf8')
const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')
const text = (html) => html.replace(/<[^>]+>/g, '').replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&').replace(/\s+/g, ' ').trim()

function copyDir(src, dst) {
  mkdirSync(dst, { recursive: true })
  for (const name of readdirSync(src)) {
    if (name === '.DS_Store') continue
    const s = join(src, name)
    const d = join(dst, name)
    if (statSync(s).isDirectory()) copyDir(s, d)
    else copyFileSync(s, d)
  }
}

function lastmod(paths) {
  try {
    const iso = execFileSync('git', ['log', '-1', '--format=%cs', '--', ...paths], { cwd: root, encoding: 'utf8' }).trim()
    if (iso) return iso
  } catch (e) {}
  return new Date().toISOString().slice(0, 10)
}

function duration(s) {
  const m = Math.floor(s / 60)
  const r = Math.round(s - m * 60)
  return m ? `${m} min ${r} s` : `${r} s`
}

const seo = JSON.parse(read(join(here, 'games.json')))
const games = seo.map((g) => {
  const meta = JSON.parse(read(join(root, 'gallery', g.slug, 'meta.json')))
  return { ...g, ...meta, title: meta.title }
}).sort((a, b) => (a.order || 0) - (b.order || 0))

const PLAY = '<svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><path d="M7 4.6v14.8c0 .8.9 1.3 1.6.9l11.6-7.4c.6-.4.6-1.4 0-1.8L8.6 3.7C7.9 3.3 7 3.8 7 4.6z"/></svg>'

function made(g) {
  return `Made in ${duration(g.wall_seconds)} and ${g.agent_turns} agent turns for $${g.cost_usd.toFixed(2)}`
}

function cards(R) {
  return games.map((g, i) => `<a class="card ${g.size}" href="${R}${g.slug}/" data-clip="${R}assets/media/clips/${g.slug}.mp4" data-rise style="--d:${(i % 3) * 90}">
<div class="media"><img src="${R}${g.slug}/cover.jpg" width="1280" height="720" alt="${esc(`Screenshot of ${g.title}, the ${g.kind.toLowerCase()}`)}" loading="lazy" decoding="async"></div>
<span class="go" aria-hidden="true">${PLAY}</span>
<div class="body"><span class="kind">${esc(g.kind)}</span><h3>${esc(g.title)}</h3><p class="line">${esc(g.line)}</p><p class="made">${made(g)}</p></div>
</a>`).join('\n')
}

function prompts(R) {
  return games.map((g) => `<li class="pr" data-reveal>
<a class="pr-cover" href="${R}${g.slug}/"><img src="${R}${g.slug}/cover.jpg" width="1280" height="720" alt="${esc(`Screenshot of ${g.title}`)}" loading="lazy" decoding="async"></a>
<div><h3><a href="${R}${g.slug}/">${esc(g.title)}</a></h3>
<blockquote>${esc(g.prompt)}</blockquote>
<p class="made">${made(g)}. <a href="${R}${g.slug}/">Play it</a> or read <a href="${REPO}/blob/main/gallery/${g.slug}/transcript.md">the transcript</a>.</p></div>
</li>`).join('\n')
}

function gameLinks(R) {
  return games.map((g) => `<li><a href="${R}${g.slug}/">${esc(g.title)}</a></li>`).join('\n')
}

function faqLd(html) {
  const qa = []
  const re = /<details><summary>([\s\S]*?)<\/summary><div class="a">([\s\S]*?)<\/div><\/details>/g
  let m
  while ((m = re.exec(html))) qa.push({ '@type': 'Question', name: text(m[1]), acceptedAnswer: { '@type': 'Answer', text: text(m[2]) } })
  if (!qa.length) return ''
  return `<script type="application/ld+json">\n${JSON.stringify({ '@context': 'https://schema.org', '@type': 'FAQPage', mainEntity: qa })}\n</script>`
}

function crumbs(name, path) {
  return `<script type="application/ld+json">\n${JSON.stringify({ '@context': 'https://schema.org', '@type': 'BreadcrumbList', itemListElement: [
    { '@type': 'ListItem', position: 1, name: 'Playset', item: BASE },
    { '@type': 'ListItem', position: 2, name, item: BASE + path }
  ] })}\n</script>`
}

function og(img, w, h, alt) {
  return [
    `<meta property="og:image" content="${img}">`,
    `<meta property="og:image:width" content="${w}">`,
    `<meta property="og:image:height" content="${h}">`,
    `<meta property="og:image:alt" content="${esc(alt)}">`,
    '<meta name="twitter:card" content="summary_large_image">',
    `<meta name="twitter:image" content="${img}">`,
    `<meta name="twitter:image:alt" content="${esc(alt)}">`
  ].join('\n')
}

function twitter(html) {
  const t = (html.match(/<meta property="og:title" content="([^"]*)"/) || [])[1]
  const d = (html.match(/<meta property="og:description" content="([^"]*)"/) || [])[1]
  return (t ? `<meta name="twitter:title" content="${t}">\n` : '') + (d ? `<meta name="twitter:description" content="${d}">` : '')
}

const partial = (n) => read(join(here, 'partials', n + '.html'))
const mini = (s) => s.replace(/\s*\n\s*/g, '').replace(/\s*([{};,>])\s*/g, '$1').replace(/;}/g, '}')
const css = mini(read(join(here, 'static', 'assets', 'site.css')))
const pagesCss = mini(read(join(here, 'static', 'assets', 'pages.css')))
const OG_ALT = 'Playset: games Claude Code made, playtested by bots'

copyDir(join(here, 'static'), out)
copyFileSync(join(root, 'docs', 'social-preview.png'), join(out, 'social-preview.png'))

const pagesDir = join(here, 'pages')
const pages = []
function walk(dir) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name)
    if (statSync(p).isDirectory()) walk(p)
    else if (name.endsWith('.html')) pages.push(p)
  }
}
walk(pagesDir)

const sitemap = []
for (const src of pages) {
  const rel = relative(pagesDir, src)
  const is404 = rel === '404.html'
  const path = is404 ? '' : rel.replace(/index\.html$/, '')
  const depth = path.split('/').filter(Boolean).length
  const R = is404 ? '/playset/' : '../'.repeat(depth)
  const key = path.replace(/\/$/, '')
  let html = read(src)
  const nav = partial('nav').replace(`data-nav="${key}"`, `data-nav="${key}" aria-current="page"`)
  html = html
    .replace('<!--#og-->', og(BASE + 'social-preview.png', 1280, 640, OG_ALT) + '\n' + twitter(html))
    .replace('<!--#head-->', partial('head'))
    .replace('<!--#nav-->', nav)
    .replace('<!--#footer-->', partial('footer'))
    .replace('<!--#install-->', partial('install'))
    .replace('<!--#cards-->', () => cards(R))
    .replace('<!--#prompts-->', () => prompts(R))
    .replace('<!--#gamelinks-->', () => gameLinks(R))
    .replace(/<!--#crumbs:([^>]*?)-->/, (_, n) => crumbs(n, path))
    .replace('<!--#squares-->', () => partial('squares'))
    .replace('<!--#report-->', () => partial('report'))
  html = html.replace('<!--#faqld-->', () => faqLd(html))
  html = html.replace(/\{\{R\}\}/g, R)
  html = html.replace(`<link rel="stylesheet" href="${R}assets/site.css">`, () => `<style>${(path || is404 ? css + pagesCss : css).replace(/url\(figtree\.woff2\)/g, `url(${R}assets/figtree.woff2)`)}</style>`)
  const left = html.match(/\{\{[A-Z]+\}\}|<!--#[a-z]+-->/)
  if (left) throw new Error(`${rel}: unfilled ${left[0]}`)
  const dst = join(out, rel)
  mkdirSync(dirname(dst), { recursive: true })
  writeFileSync(dst, html)
  if (!is404) sitemap.push({ loc: BASE + path, lastmod: lastmod([join('site', 'pages', rel), 'site/partials', 'site/static/assets']) })
}

const PATCH_STYLE = '<style>#title-card .made{margin:-18px 0 30px;max-width:56ch;font-size:14px;line-height:1.5;color:var(--mute);text-wrap:balance;-webkit-user-select:text;user-select:text}#title-card .made a{color:var(--text);text-underline-offset:2px}@media (max-height:460px){#title-card .made{display:none}}</style>'
for (const g of games) {
  const file = join(out, g.slug, 'index.html')
  if (!existsSync(file)) { console.error(`missing game page ${g.slug}/index.html: run playset site gallery first`); process.exit(1) }
  const url = BASE + g.slug + '/'
  const img = url + 'cover.jpg'
  const alt = `Screenshot of ${g.title}, the ${g.kind.toLowerCase()}`
  const ld = [
    { '@context': 'https://schema.org', '@type': 'VideoGame', name: g.title, description: g.description, url, image: img, gamePlatform: 'Web browser', applicationCategory: 'GameApplication', operatingSystem: 'Any (browser with WebGPU or WebGL2)', offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' }, author: { '@type': 'Person', name: 'mikamika06', url: 'https://github.com/mikamika06' } },
    { '@context': 'https://schema.org', '@type': 'BreadcrumbList', itemListElement: [
      { '@type': 'ListItem', position: 1, name: 'Playset', item: BASE },
      { '@type': 'ListItem', position: 2, name: 'Games', item: BASE + '#games' },
      { '@type': 'ListItem', position: 3, name: g.title, item: url }
    ] }
  ]
  const head = [
    `<link rel="canonical" href="${url}">`,
    '<link rel="icon" href="../favicon.svg" type="image/svg+xml">',
    '<meta property="og:site_name" content="Playset">',
    `<meta property="og:url" content="${url}">`,
    og(img, 1280, 720, alt),
    `<meta name="twitter:title" content="${esc(g.page_title)}">`,
    `<meta name="twitter:description" content="${esc(g.description)}">`,
    ...ld.map((o) => `<script type="application/ld+json">${JSON.stringify(o)}</script>`),
    PATCH_STYLE,
    `<script>(()=>{const t=document.title;Object.defineProperty(document,'title',{configurable:true,get(){return t},set(){}})})()</script>`,
    '<script data-goatcounter="https://mikamika06.goatcounter.com/count" async src="https://gc.zgo.at/count.js"></script>'
  ].join('\n')
  let html = read(file)
  if (html.includes('<link rel="canonical"')) { console.error(`${g.slug}: already patched, build into a fresh folder`); process.exit(1) }
  const before = html
  html = html
    .replace(/<title>[^<]*<\/title>/, `<title>${esc(g.page_title)}</title>`)
    .replace(/<meta name="description" content="[^"]*">/, `<meta name="description" content="${esc(g.description)}">`)
    .replace(/<meta property="og:title" content="[^"]*">/, `<meta property="og:title" content="${esc(g.page_title)}">`)
    .replace(/<meta property="og:description" content="[^"]*">/, `<meta property="og:description" content="${esc(g.description)}">`)
    .replace(/<meta property="og:image" content="[^"]*">\n?/, '')
    .replace('</head>', head + '\n</head>')
    .replace('<h1 id="game-title"></h1>', `<h1 id="game-title">${esc(g.title)}</h1>`)
    .replace('<div class="by">Made with Playset</div>', `<div class="by">Made with Playset</div>\n<p class="made">Made by Claude Code with <a href="../">Playset</a> from one sentence: "${esc(g.prompt)}" <a href="${REPO}/blob/main/gallery/${g.slug}/transcript.md">Transcript</a></p>`)
  for (const must of ['<link rel="canonical"', `<title>${esc(g.page_title)}</title>`, `>${esc(g.title)}</h1>`, 'class="made"']) {
    if (!html.includes(must)) { console.error(`${g.slug}: could not patch ${must}`); process.exit(1) }
  }
  if (html !== before) writeFileSync(file, html)
  sitemap.push({ loc: url, lastmod: lastmod([join('gallery', g.slug)]) })
}

writeFileSync(join(out, 'sitemap.xml'), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${sitemap.map((u) => `<url><loc>${u.loc}</loc><lastmod>${u.lastmod}</lastmod></url>`).join('\n')}\n</urlset>\n`)
writeFileSync(join(out, '.nojekyll'), '')
console.log(`site: ${pages.length} pages, ${games.length} game pages patched, ${sitemap.length} URLs in sitemap.xml`)
