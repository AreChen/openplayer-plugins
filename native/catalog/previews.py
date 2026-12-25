"""Build static, localized-independent marketplace illustrations from the shipped glyphs and palettes."""
import sys
from pathlib import Path
import themes

ACCENTS = ('74e4dc','ffbc76','b3fa87','78bfff','c1a6ff','fb9baa','68ddf3','f7c475','abafff','7ddcac','e1a2fa')


def art(slug, accent):
    bg, surface, panel, ink, *rest = themes.PALETTES.get(slug, ('10151f','19202f','202c40',accent,10))
    radius = rest[-1]
    rounded = slug == 'rounded'
    width, cap, join = (2.3,'round','round') if rounded else (1.45,'square','miter')
    def icon(key,x,y,scale):
        d = themes.PATHS.get(key, themes.PLUGIN_PATHS.get(key))
        return (f'<path transform="translate({x} {y}) scale({scale})" stroke="#{ink}" fill="none" '
                f'stroke-width="{width}" stroke-linecap="{cap}" stroke-linejoin="{join}" d="{d}"/>')
    def box(x,y,w,h,r,color,alpha=1):
        return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="#{color}" opacity="{alpha}"/>'
    scene = f'''<svg xmlns="http://www.w3.org/2000/svg" width="800" height="400" viewBox="0 0 800 400">
      <defs><radialGradient id="light"><stop stop-color="#{ink}" stop-opacity=".22"/>
      <stop offset="1" stop-color="#{ink}" stop-opacity="0"/></radialGradient></defs>
      <rect width="800" height="400" fill="#{bg}"/><ellipse cx="450" cy="162" rx="470" ry="294" fill="url(#light)"/>'''
    if slug in themes.PALETTES:
        scene += box(68,32,664,336,radius*2,surface)
        scene += box(82,46,636,235,radius,bg)
        scene += f'<circle cx="552" cy="137" r="60" fill="#{ink}" opacity=".9"/>'
        for i in range(3):
            scene += f'<path fill="#{panel}" opacity="{.5+i*.25}" d="M82 {136+i*36} Q258 {38+i*57} 423 {172+i*33} T718 {126+i*41} V266 H82Z"/>'
        scene += icon('play',347,104,4.5) + icon('previous',103,298,2) + icon('pause',171,298,2)
        scene += box(250,318,264,7,4,panel)+box(250,318,146,7,4,ink)+box(386,311,21,21,11,ink)
        scene += icon('volumeHigh',568,298,2)+icon('fullscreen',638,298,2)
    elif slug in ('outline','rounded'):
        for i,key in enumerate(['previous','play','pause','next','fullscreen','folder','volumeHigh','settings','subtitles','record']):
            x,y = 64+i%5*138,71+i//5*138
            scene += box(x,y,120,120,24 if rounded else 10,surface) + icon(key,x+20,y+20,3.3)
    else:
        scene += box(70,50,660,300,22,surface)
        scene += box(92,72,242,255,17,bg)+icon(slug,128,115,7)
        for n,w in enumerate((210,106)):
            scene += box(372,95+30*n,w,12,6,ink,1-.6*n)
        if slug in ('ai.subtitles','subtitle.typography','network.stream','iptv'):
            for i in range(37):
                h = 10+((i*73+17)**2%98)
                scene += box(372+i*9,231-h/2,5,h,3,ink,.38+.6*(i%4)/3)
            scene += box(372,300,250,6,3,ink)
        elif slug in ('media.library','multi.stream.wall'):
            for j in range(4):
                scene += box(372+j*86,177,74,126,10,ink,.23+j*.14)
                scene += box(381+j*86,269,49,5,2,surface)
        else:
            for i in range(5):
                scene += box(372+i*66,182,58,108,7,ink,.13+i*.12)
                scene += f'<circle cx="{387+73*i}" cy="{256-i*11}" r="10" fill="#{ink}"/>'
            scene += box(372,308,324,5,3,ink,.4)+box(437,305,192,11,5,ink)
    return scene+'</svg>'


if __name__ == '__main__':
    out = Path(sys.argv[1])
    out.mkdir(exist_ok=True,parents=True)
    for i,slug in enumerate([*themes.LABELS,*themes.PLUGIN_PATHS]):
        key = ('theme.'+slug.replace('-','.')) if slug in themes.LABELS else slug
        (out/f'dev.openplayer.{key}.svg').write_text(art(slug,ACCENTS[i%len(ACCENTS)]),encoding='utf8')
