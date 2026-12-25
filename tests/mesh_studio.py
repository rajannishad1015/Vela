from studio_output import generate
for ext in ['blend','png']:
    generate('TwinBore','n24','daylight',1440,810,16,'TwinBore-Day.'+ext,lighting=dict(rotation_deg=32,strength=1.4,softness=1.4,bounces=3))
