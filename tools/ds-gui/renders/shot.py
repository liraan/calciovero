import asyncio, sys, re, json, pathlib
from playwright.async_api import async_playwright
src, outdir = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
shim = pathlib.Path(__file__).with_name('shim.js').read_text()
async def main():
    async with async_playwright() as p:
        b = await p.chromium.launch()
        for f in sorted(src.glob('*.dc.html')):
            s = f.read_text()
            w,h = (lambda d:(d['width'],d['height']))(json.loads(re.search(r"data-props='(.*?)'",s).group(1))['$preview'])
            s = s.replace('<script src="./support.js"></script>', '<script>'+shim+'</script>')
            pg = await b.new_page(viewport={"width":w,"height":h}, device_scale_factor=2)
            msgs=[]; pg.on('console', lambda m: msgs.append(m.text))
            await pg.set_content(s, wait_until='networkidle', timeout=60000)
            await pg.wait_for_timeout(800)
            out = outdir / (f.name.replace('.dc.html','.png'))
            await pg.screenshot(path=str(out))
            print(f.name, w, h, [m for m in msgs][:3])
            await pg.close()
        await b.close()
asyncio.run(main())
