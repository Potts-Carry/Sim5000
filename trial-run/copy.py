# copy.py SIMULATE MANIFEST: makes a copy of the simulator start with the Longitude and look where one says, and
# has the workspace of MANIFEST build with it. For trials only.
import pathlib,re,sys
top=pathlib.Path(sys.argv[1]).resolve(); man=pathlib.Path(sys.argv[2])
def ed(p,a,b):
    p=top/p; s=p.read_text(encoding='utf-8'); assert s.count(a)==1,(p,s.count(a)); p.write_text(s.replace(a,b),encoding='utf-8',newline='\n')
ed('apps/simulate-app/src/camera_view.rs','''            crate::vehicles::longitude::eye_frd_m(),
            0.0,
            -2.5_f64.to_radians(),''','''            crate::vehicles::longitude::eye_frd_m(),
            0.0,
            std::env::var("TRIAL_LOOK_DEG").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(-2.5).to_radians(),''')
ed('apps/simulate-app/src/app.rs','''        app.apply_launch_options()?;
''','''        app.apply_launch_options()?;
        if std::env::var_os("TRIAL_LONGITUDE").is_some() {
            app.flight.select_vehicle(crate::vehicles::FreeFlightVehicle::JsbsimLongitude)?;
            info!(menu = app.esc_menu.is_open(), "the trial starts with the Longitude");
        }
''')
rows=[]
for f in top.rglob('Cargo.toml'):
    if {'target','flightdeck-ffi','sim-py','fuzz'} & set(f.parts): continue
    m=re.search(r'^\[package\]\s(?:.*\n)*?name\s*=\s*"([^"]+)"',f.read_text(encoding='utf-8'),re.M)
    if m: rows.append(f'{m[1]} = {{ path = "{f.parent.as_posix()}" }}')
s=man.read_text(encoding='utf-8')
man.write_text(s+'\n[patch."https://github.com/SokolySystems/Simulate"]\n'+'\n'.join(sorted(set(rows)))+'\n',encoding='utf-8',newline='\n')
print(len(rows),'crates of the copy')
