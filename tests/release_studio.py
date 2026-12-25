"""Rebuild the paired HDRI renders and editable copies in a disposable source tree."""
from studio_output import generate
board=('SurfaceBoard','n38','daylight',1200,675,16)
villa=('Solstice','n583','blue_hour',2400,1260,16)
twilight=dict(rotation_deg=-147,strength=.86,softness=1.25,bounces=4)
day=dict(rotation_deg=25,strength=1,softness=1.3,bounces=3)
generate(*board,'SurfaceBoard.blend',lighting=day)
generate(*villa,'Solstice.blend',lighting=twilight)
generate(*board,'SurfaceBoard.png',lighting=day)
generate(*villa,'Glass.png',crop=[1310,262,496,336],lighting=twilight)
generate(*villa[:5],32,'Glass32.png',crop=[1310,262,496,336],lighting=twilight)
generate(*villa,'Solstice.png',lighting=twilight)
