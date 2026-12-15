"""Genera la versión de un solo archivo desde el código de la carpeta web."""
from pathlib import Path
import base64
import re

base = Path(__file__).resolve().parents[1]
web = base / 'web'
out = base / 'TrackerMex-Prototipo.html'

def leer(path):
    return path.read_text(encoding='utf-8')

html = leer(web / 'index.html')
patron = r'<script defer src="([\w.-]+)"></script>\n?'
modulos = re.findall(patron, html)
if not modulos:
    raise ValueError('No se encontraron módulos de JavaScript en index.html.')
html = re.sub(patron, '', html)
html = re.sub(r'<link rel="preload".*?>\n', '', html)
html = html.replace('<link rel="stylesheet" href="styles.css">',
                    '<style>\n' + leer(web / 'styles.css') + '\n</style>')
scripts = ['<script>\n// ' + name + '\n' + leer(web / name) + '\n</script>' for name in modulos]
html = html.replace('</body>', '\n' + '\n'.join(scripts) + '\n</body>')
tipos = {'.webp':'image/webp', '.svg':'image/svg+xml', '.woff2':'font/woff2',
         '.png':'image/png', '.jpg':'image/jpeg', '.jpeg':'image/jpeg'}
for asset in sorted((web / 'assets').iterdir(), reverse=True):
    if asset.suffix == '.txt':
        aviso = '<script type="text/plain" data-license="' + asset.name + '">\n'
        html = html.replace('</head>', aviso + leer(asset) + '</script>\n</head>')
    elif asset.suffix in tipos:
        contenido = base64.b64encode(asset.read_bytes()).decode('ascii')
        uri = 'data:' + tipos[asset.suffix] + ';base64,' + contenido
        html = html.replace('assets/' + asset.name, uri)
if 'assets/' in html or re.search(r'<script[^>]* src=', html):
    raise ValueError('Quedaron referencias externas. Revisa los recursos antes de exportar.')
out.write_bytes(html.encode('utf-8'))
print('HTML generado en', out)
