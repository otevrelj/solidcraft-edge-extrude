wit_bindgen::generate!({path:"wit",world:"command-plugin"});
use craft::plugin::{
    commands,
    types::{FieldFailure, PluginError},
};
use exports::craft::plugin::entry::Guest;
use serde_json::{json, Value as V};
type R<T> = Result<T, PluginError>;
type P = [f64; 3];
fn bad(reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: "edge".into(),
        reason: reason.to_string(),
    })
}
fn run(c: &str, p: V) -> R<V> {
    serde_json::from_str(&commands::run(c, &p.to_string())?).map_err(bad)
}
fn vec3(v: &V) -> R<P> {
    serde_json::from_value(v.clone()).map_err(bad)
}
fn sub(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn dot(a: P, b: P) -> f64 {
    (0..3).map(|i| a[i] * b[i]).sum()
}
fn cross(a: P, b: P) -> P {
    std::array::from_fn(|i| a[(i + 1) % 3] * b[(i + 2) % 3] - a[(i + 2) % 3] * b[(i + 1) % 3])
}
fn unit(v: P) -> R<P> {
    let l = dot(v, v).sqrt();
    if l < 1e-8 {
        return Err(bad("Nevhodná rovina"));
    }
    Ok(v.map(|n| n / l))
}
fn selected(item: &V) -> R<V> {
    run("select.set", json!({"items":[item]}))?;
    Ok(run("selection.get", json!({}))?["items"][0].clone())
}
fn curve(v: V) -> R<String> {
    v["created"]["curves"][0]
        .as_str()
        .map(String::from)
        .ok_or_else(|| bad("Chybí křivka"))
}
struct Plugin;
impl Guest for Plugin {
    fn execute(entry: String, params: String) -> R<String> {
        let result = execute(&params);
        if entry == "osazeni" {
            return result;
        }
        result.map_err(english)
    }
}
fn execute(params: &str) -> R<String> {
    let p: V = serde_json::from_str(params).map_err(bad)?;
    let e = selected(&p["edge"][0])?;
    let line = e["curve"] == "line";
    if !line && e["curve"] != "circle" && e["curve"] != "arc" {
        return Err(bad("Vyberte úsečku, kružnici nebo oblouk."));
    }
    let body = &e["body"];
    let start = vec3(&e["start"])?;
    let o = if line { start } else { vec3(&e["center"])? };
    let x = unit(sub(if line { vec3(&e["end"])? } else { start }, o))?;
    let mut face_name = None;
    let n = if !p["face"][0].is_null() {
        let f = selected(&p["face"][0])?;
        if f["body"] != *body || f["planar"] != true {
            return Err(bad("Vyberte rovinnou stěnu stejného dílu."));
        }
        face_name = f["name"].as_str().map(String::from);
        let n = vec3(&f["surface"]["normal"])?;
        if dot(n, x).abs() > 1e-6
            || dot(n, sub(o, vec3(&f["surface"]["point"])?)).abs() > 1e-5
            || (!line && dot(n, vec3(&e["axis"])?).abs() < 0.999999)
        {
            return Err(bad("Hrana neleží na zvolené rovině."));
        }
        n
    } else if line {
        let z = if x[2].abs() < 0.99 {
            [0., 0., 1.]
        } else {
            [0., 1., 0.]
        };
        unit(cross(x, cross(z, x)))?
    } else {
        // A circle's axis need not be the outward face normal. Probe both rims
        // beside the edge to distinguish the end face from the cylindrical wall.
        let axis = unit(vec3(&e["axis"])?)?;
        let mid = vec3(&e["point"])?;
        let u = unit(sub(mid, o))?;
        let r = e["radius"].as_f64().unwrap_or(1.);
        let eps = (r * 0.001).min(0.01);
        let points: Vec<P> = [-eps, eps, -eps * 0.05, eps * 0.05]
            .iter()
            .map(|t| std::array::from_fn(|i| mid[i] + u[i] * t))
            .collect();
        let q = run(
            "inspect.classify_points",
            json!({"body":body,"points":points}),
        )?;
        let mut normal = axis;
        for hit in q["results"].as_array().into_iter().flatten() {
            if hit["class"] == "on" {
                let v = vec3(&hit["normal"])?;
                if dot(v, axis).abs() > 0.999999 {
                    normal = v;
                    break;
                }
            }
        }
        normal
    };
    let y = unit(cross(n, x))?;
    let num = |key: &str, val: f64| p[key].as_f64().unwrap_or(val);
    let w = num("width", 2.);
    let h = num("height", 3.);
    // Keep x and the sketch normal fixed so span and reverse retain their meaning.
    // Probe the trimmed face on both sides, independent of edge orientation.
    let mut side = 1.;
    if line {
        if let Some(face) = face_name {
            let end = vec3(&e["end"])?;
            let eps = (e["length_mm"].as_f64().unwrap_or(1.) * 0.001).min(0.01);
            let points: Vec<P> = [eps, -eps, eps * 0.05, -eps * 0.05]
                .iter()
                .map(|t| std::array::from_fn(|i| (start[i] + end[i]) * 0.5 + t * y[i]))
                .collect();
            let q = run(
                "inspect.classify_points",
                json!({"body":body,"face":face,"points":points}),
            )?;
            for i in [0usize, 2] {
                let pos = q["results"][i]["class"] == "on";
                let neg = q["results"][i + 1]["class"] == "on";
                if pos != neg {
                    side = if pos { 1. } else { -1. };
                    break;
                }
            }
        }
        if p["flip"] == true {
            side = -side;
        }
    }
    let d = (num("offset", 0.) + w / 2.) * side;
    let limit = if line {
        e["length_mm"].as_f64().ok_or_else(|| bad("Chybí délka"))?
    } else {
        e["angle_deg"].as_f64().unwrap_or(360.)
    };
    // Both endpoints share the last, optional row in the native dialog.
    let span = p["span"].as_str().unwrap_or("0 – 0");
    let (a, b) = range(span, limit)?;
    if b > limit + 1e-7 || a >= b || a < 0. || h <= 0. || w <= 0. {
        return Err(range_error(limit));
    }
    let radius = e["radius"].as_f64().unwrap_or(0.);
    if !line && radius - d <= w / 2. {
        return Err(bad("Příliš široké osazení."));
    }
    // For a flush cut on an expanding cone, extend only the outside
    // of the cutting profile, preserving the shoulder radius at the rim.
    let mut extra = 0.;
    if !line && p["cut"] == true && num("offset", 0.) == 0. {
        let inward = if p["reverse"] == true {
            n
        } else {
            n.map(|v| -v)
        };
        if let Some(names) = e["name"].as_str() {
            for face in names.split('|') {
                let q = run(
                    "inspect.classify_points",
                    json!({"body":body,"face":face,"points":[start]}),
                )?;
                if q["results"][0]["class"] != "on" {
                    continue;
                }
                let normal = vec3(&q["results"][0]["normal"])?;
                let radial = dot(normal, x);
                if radial > 1e-5 {
                    let slope = -dot(normal, inward) / radial;
                    if slope > 1e-7 {
                        extra = h * slope + 0.02;
                    }
                }
            }
        }
    }
    let measure = || -> R<(u64, f64)> {
        let m = run("inspect.measure", json!({"bodies":[body]}))?;
        let b = &m["bodies"][0];
        if b["closed"] != true {
            return Err(bad("Těleso není uzavřené."));
        }
        Ok((
            b["kernel"]["shells"]
                .as_u64()
                .ok_or_else(|| bad("Chybí počet skořepin."))?,
            b["volume_mm3"]
                .as_f64()
                .ok_or_else(|| bad("Chybí objem."))?,
        ))
    };
    let (shells, before) = measure()?;
    let sk = run(
        "sketch.create",
        json!({"plane":{"origin":o,"x_dir":x,"y_dir":y},"project_edges":false}),
    )?["sketch"]
        .clone();
    let mid = vec3(&e["point"])?;
    let proj = run(
        "sketch.project",
        json!({"refs":[{"body":body,"edge":mid}],"projection_link":true,"construction":line || d.abs()>1e-8}),
    )?;
    if proj["links"][0].is_null() {
        return Err(bad("Chybí vazba na hranu."));
    }
    let mut id = curve(proj)?;
    if line {
        let l = curve(run(
            "sketch.line",
            json!({"points":[[a,d],[b,d]],"connect":false}),
        )?)?;
        for (end, gap) in [(".start", a), (".end", (limit - b).max(0.))] {
            for (axis, val) in [("distance_x", gap), ("distance_y", d.abs())] {
                run(
                    "sketch.dimension",
                    json!({"entities":[format!("{id}{end}"),format!("{l}{end}")],"type":axis,"value":val}),
                )?;
            }
        }
        id = l;
    } else {
        let m = sub(mid, o);
        if d.abs() > 1e-8 {
            let side = if d > 0. {
                [0., 0.]
            } else {
                [2. * dot(m, x), 2. * dot(m, y)]
            };
            id = curve(run(
                "sketch.offset",
                json!({"curves":[id],"distance":d.abs(),"side":side,"chain":false}),
            )?)?;
        }
        if a > 1e-7 || b < limit - 1e-7 {
            run("sketch.construction", json!({"curves":[id],"value":true}))?;
            let sign = if limit < 359.999999 && dot(m, y) < 0. {
                -1.
            } else {
                1.
            };
            let pt = |t: f64| {
                [
                    (radius - d) * t.to_radians().cos(),
                    sign * (radius - d) * t.to_radians().sin(),
                ]
            };
            let arc = curve(run(
                "sketch.arc.center_point",
                json!({"center":[0,0],"start":pt(a),"sweep":sign*(b-a),"connect":false}),
            )?)?;
            run(
                "sketch.constraint.coincident",
                json!({"a":format!("{arc}.center"),"b":format!("{id}.center")}),
            )?;
            run("sketch.constraint.equal", json!({"a":arc,"b":id}))?;
            for (end, t) in [("start", a), ("end", b)] {
                let v = pt(t);
                let l = curve(run(
                    "sketch.line",
                    json!({"points":[v.map(|z|z*0.25),v.map(|z|z*2.)],"construction":true,"connect":false}),
                )?)?;
                run(
                    "sketch.constraint.fix",
                    json!({"entities":[l],"fixed":true}),
                )?;
                run(
                    "sketch.constraint.coincident",
                    json!({"a":format!("{arc}.{end}"),"b":l}),
                )?;
            }
            id = arc;
        }
    }
    if run("sketch.solve", json!({}))?["dof"] != 0 {
        return Err(bad("Skica není plně určená."));
    }
    run("sketch.finish", json!({}))?;
    let cut = p["cut"] == true;
    let dir = if cut != (p["reverse"] == true) {
        "negative"
    } else {
        "positive"
    };
    let op = if cut { "cut" } else { "join" };
    let mut args = json!({"sketch":sk,"curves":[id],"thin":true,"side":"center","thickness":w,"distance":h,"direction":dir,"targets":[body],"operation":op});
    if extra > 0. {
        args["side"] = json!("two_sides");
        args["thickness"] = json!(w / 2.);
        args["thickness2"] = json!(w / 2. + extra);
    }
    let r = run("solid.extrude", args)?;
    if !r["created_bodies"][0].is_null()
        || !r["removed_bodies"][0].is_null()
        || r["changed_bodies"][0].is_null()
    {
        return Err(bad("Zkontrolujte směr a odsazení."));
    }
    let (count, after) = measure()?;
    if count > shells || (after - before) * (if cut { -1. } else { 1. }) <= 1e-7 {
        return Err(bad(
            "Profil je oddělený nebo nemění objem. Zkontrolujte stranu a směr.",
        ));
    }
    Ok(r.to_string())
}
export!(Plugin);

fn range_error(limit: f64) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: "span".into(),
        reason: format!("Neplatný rozsah. 0 ≤ Od < Do ≤ {limit:.4}."),
    })
}
fn range(s: &str, limit: f64) -> R<(f64, f64)> {
    let s = s.trim().replace(',', ".");
    if s.is_empty() {
        return Ok((0., limit));
    }
    let (left, right) = ["–", "→", "..", ";", "-"]
        .iter()
        .find_map(|sep| s.split_once(sep))
        .ok_or_else(|| range_error(limit))?;
    let parse = |v: &str| {
        v.trim()
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
            .ok_or_else(|| range_error(limit))
    };
    let a = parse(left)?;
    let b = parse(right)?;
    Ok((a, if b == 0. { limit } else { b }))
}
fn english(e: PluginError) -> PluginError {
    if let PluginError::InvalidInput(mut f) = e {
        f.reason = match f.reason.as_str() {
            "Nevhodná rovina" => "Invalid sketch plane.".into(),
            "Chybí křivka" => "Missing curve.".into(),
            "Vyberte úsečku, kružnici nebo oblouk." => {
                "Select a straight edge, circle or arc.".into()
            }
            "Vyberte rovinnou stěnu stejného dílu." => {
                "Select a planar face on the same body.".into()
            }
            "Hrana neleží na zvolené rovině." => {
                "The edge must lie in the selected plane.".into()
            }
            "Chybí délka" => "Missing edge length.".into(),
            "Příliš široké osazení." => "Reduce the width or offset.".into(),
            "Těleso není uzavřené." => "The body must be closed.".into(),
            "Chybí počet skořepin." => "Missing shell count.".into(),
            "Chybí objem." => "Missing volume.".into(),
            "Chybí vazba na hranu." => "No link to the source edge.".into(),
            "Skica není plně určená." => "The sketch is underconstrained.".into(),
            "Zkontrolujte směr a odsazení." => "Check the direction and offset.".into(),
            "Profil je oddělený nebo nemění objem. Zkontrolujte stranu a směr." => {
                "The profile is detached or changes no volume. Check the side and direction.".into()
            }

            other => other
                .replace("Neplatný rozsah.", "Invalid range.")
                .replace(" Od ", " Start ")
                .replace(" Do ", " End "),
        };
        PluginError::InvalidInput(f)
    } else {
        e
    }
}
