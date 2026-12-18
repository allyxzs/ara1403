//! Trilingual shadow-overlap stage page for ARA 1403 (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1403 — Eclipse Scout</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 85% -10%,#4c0519,transparent),radial-gradient(760px 520px at -10% 110%,#2e1065,transparent),#12060d;color:#fff1f2}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ffe4e6;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#fb7185,#f43f5e);color:#2a060d}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#fbcfe8;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.stage{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:20px;align-items:center}
.orbit{position:relative;height:300px;border-radius:22px;overflow:hidden;background:radial-gradient(420px 260px at 50% 40%,rgba(251,113,133,.22),transparent),#0b0308;border:1px solid rgba(255,255,255,.12)}
.sun{position:absolute;width:190px;height:190px;border-radius:50%;left:50%;top:50%;transform:translate(-50%,-50%);background:radial-gradient(circle at 38% 34%,#fff7ed,#fda4af 45%,#fb7185 78%);box-shadow:0 0 70px rgba(251,113,133,.75)}
.moon{position:absolute;width:182px;height:182px;border-radius:50%;top:50%;transform:translate(-50%,-50%);background:radial-gradient(circle at 35% 32%,#3f3f46,#09090b 72%);box-shadow:inset -14px -10px 34px rgba(251,113,133,.35);transition:left .15s}
.bignum{font-size:clamp(52px,8vw,84px);font-weight:900;line-height:1;color:#fb7185}
input[type=range]{width:100%;accent-color:#fb7185;height:34px}
input[type=date]{background:#1c0a12;color:#fff1f2;border:1px solid rgba(255,255,255,.25);border-radius:999px;padding:10px 16px;font:inherit}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:14px}
.ev{border-radius:22px;padding:18px;background:rgba(255,255,255,.055);border:2px solid rgba(255,255,255,.12);cursor:pointer}
.ev.sel{border-color:#fb7185}.ev.solar{border-top:6px solid #fb7185}.ev.lunar{border-top:6px solid #a78bfa}
.ev b{font-size:42px;display:block;color:#fff}.ev small{color:#f9a8d4;line-height:1.5;display:block}
.tag{display:inline-block;border-radius:999px;padding:4px 12px;font-weight:800;font-size:13px;background:rgba(251,113,133,.18);color:#fecdd3;margin-right:6px}
.note{color:#f0abfc;font-size:14px;line-height:1.6;margin-top:14px}
li{line-height:1.65}.warn{color:#fda4af;font-weight:800}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1403</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card stage">
<div class="orbit" aria-hidden="true"><div class="sun"></div><div class="moon" id="moon"></div></div>
<div><div class="bignum"><span id="cov">62</span>%</div><p data-i18n="overlap"></p>
<label data-i18n="slide"></label><input type="range" id="slide" min="0" max="100" value="62">
<p class="note" id="stagehint"></p></div></section>
<section class="card"><h2 data-i18n="planner"></h2>
<div style="display:flex;flex-wrap:wrap;gap:12px;align-items:center">
<label><span data-i18n="from"></span> <input type="date" id="from" value="2026-12-18"></label>
<nav class="pill" id="kinds"><button data-kind="all" class="on"></button><button data-kind="solar"></button><button data-kind="lunar"></button></nav></div>
<p class="note" id="summary"></p><div class="grid" id="grid"></div></section>
<section class="card"><h2 data-i18n="safety"></h2><p class="warn" id="safetytitle"></p><ul id="checklist"></ul>
<h3 data-i18n="saros"></h3><p class="note" data-i18n="sarosbody"></p><p class="note" id="sarosnext"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Eclipse Scout",subtitle:"A shadow-overlap stage for solar and lunar eclipses 2025–2030: real dates, countdowns, general visibility and an eye-safety checklist — private and offline.",overlap:"of the disc covered on the stage",slide:"Slide the shadow across the disc",partialstage:"Partial phase: the shadow bites the disc. For a solar eclipse, certified glasses stay on for the whole partial phase.",totalstage:"Near totality on stage. In real life, only the brief total phase of a total solar eclipse is naked-eye safe — when in doubt, keep the glasses on.",planner:"Eclipse planner",from:"Count from",all:"All",solar:"Solar",lunar:"Lunar",total:"total",annular:"annular",partial:"partial",days:"days to go",today:"today!",safety:"Safety checklist",saros:"The Saros cycle",sarosbody:"Eclipses repeat in Saros series: 223 synodic months = 6,585.32 days (18 years, 11 days and about 8 hours). The extra 8 hours shift the next eclipse of the series roughly 120° of longitude westward, so the same series is rarely visible from the same place twice in a row.",sarosnext:"Selected eclipse returns (same Saros series, approx.):",limits:"Honest limits: selected major eclipses with general visibility regions. Exact local times, magnitude and whether it is visible from your street require official ephemerides (e.g. NASA/IMCCE). Eye safety: never look at the Sun without certified eclipse glasses — ordinary sunglasses are not protection.",certified_glasses:"Use certified eclipse glasses (ISO 12312-2) for every solar phase except brief totality.",never_direct:"Never look directly at the Sun, and never through binoculars, telescopes or cameras without a proper solar filter.",no_sunglasses:"Ordinary sunglasses, smoked glass and film negatives are NOT protection.",supervise_children:"Supervise children and check glasses for scratches or damage before use.",check_filter:"Inspect filters; if in doubt, use a pinhole projector instead.",naked_eye_safe:"Lunar eclipses are safe to watch with the naked eye — no glasses needed.",dark_sky:"Pick a dark spot away from street lights for the best copper-red Moon.",binoculars_ok:"Binoculars and small telescopes are safe and great for lunar detail.",dress_warm:"Dress warm: totality can last over an hour.",solarwarn:"Solar eclipse — eye protection is mandatory.",lunarwarn:"Lunar eclipse — safe for the naked eye.",err:"Could not load the plan.",upcoming:"upcoming in the catalog"},
pt:{title:"Caçador de Eclipses",subtitle:"Palco de sombras sobrepostas para eclipses solares e lunares de 2025–2030: datas reais, contagens regressivas, visibilidade geral e checklist de segurança ocular — privado e offline.",overlap:"do disco coberto no palco",slide:"Deslize a sombra sobre o disco",partialstage:"Fase parcial: a sombra morde o disco. Num eclipse solar, os óculos certificados ficam nos olhos durante toda a fase parcial.",totalstage:"Quase totalidade no palco. Na vida real, só a breve fase total de um eclipse solar total é segura a olho nu — na dúvida, mantenha os óculos.",planner:"Planejador de eclipses",from:"Contar a partir de",all:"Todos",solar:"Solar",lunar:"Lunar",total:"total",annular:"anular",partial:"parcial",days:"dias restantes",today:"hoje!",safety:"Checklist de segurança",saros:"O ciclo de Saros",sarosbody:"Os eclipses se repetem em séries de Saros: 223 meses sinódicos = 6.585,32 dias (18 anos, 11 dias e cerca de 8 horas). As 8 horas extras deslocam o próximo eclipse da série cerca de 120° de longitude para oeste, por isso a mesma série raramente é visível do mesmo lugar duas vezes seguidas.",sarosnext:"O eclipse selecionado retorna (mesma série de Saros, aprox.):",limits:"Limites honestos: eclipses principais selecionados, com regiões gerais de visibilidade. Horários locais exatos, magnitude e visibilidade da sua rua exigem efemérides oficiais (ex.: NASA/IMCCE). Segurança ocular: nunca olhe para o Sol sem óculos de eclipse certificados — óculos de sol comuns não protegem.",certified_glasses:"Use óculos de eclipse certificados (ISO 12312-2) em toda fase solar, exceto a breve totalidade.",never_direct:"Nunca olhe diretamente para o Sol, nem com binóculos, telescópios ou câmeras sem filtro solar adequado.",no_sunglasses:"Óculos de sol comuns, vidro defumado e negativos de filme NÃO protegem.",supervise_children:"Supervisione crianças e verifique riscos ou danos nos óculos antes de usar.",check_filter:"Inspecione os filtros; na dúvida, use um projetor pinhole.",naked_eye_safe:"Eclipses lunares são seguros a olho nu — sem óculos.",dark_sky:"Escolha um lugar escuro, longe de postes, para a Lua vermelho-cobre mais bonita.",binoculars_ok:"Binóculos e telescópios pequenos são seguros e ótimos para detalhes lunares.",dress_warm:"Agasalhe-se: a totalidade pode durar mais de uma hora.",solarwarn:"Eclipse solar — proteção ocular é obrigatória.",lunarwarn:"Eclipse lunar — seguro a olho nu.",err:"Não foi possível carregar o plano.",upcoming:"a caminho no catálogo"},
es:{title:"Cazador de Eclipses",subtitle:"Escenario de sombras superpuestas para eclipses solares y lunares de 2025–2030: fechas reales, cuentas atrás, visibilidad general y lista de seguridad ocular — privado y sin conexión.",overlap:"del disco cubierto en el escenario",slide:"Desliza la sombra sobre el disco",partialstage:"Fase parcial: la sombra muerde el disco. En un eclipse solar, las gafas certificadas se quedan puestas durante toda la fase parcial.",totalstage:"Casi totalidad en el escenario. En la vida real, solo la breve fase total de un eclipse solar total es segura a simple vista — ante la duda, mantén las gafas.",planner:"Planificador de eclipses",from:"Contar desde",all:"Todos",solar:"Solar",lunar:"Lunar",total:"total",annular:"anular",partial:"parcial",days:"días restantes",today:"¡hoy!",safety:"Lista de seguridad",saros:"El ciclo de Saros",sarosbody:"Los eclipses se repiten en series de Saros: 223 meses sinódicos = 6.585,32 días (18 años, 11 días y unas 8 horas). Las 8 horas extra desplazan el siguiente eclipse de la serie unos 120° de longitud hacia el oeste, por lo que la misma serie rara vez se ve desde el mismo lugar dos veces seguidas.",sarosnext:"El eclipse seleccionado regresa (misma serie de Saros, aprox.):",limits:"Límites honestos: eclipses principales seleccionados, con regiones generales de visibilidad. Los horarios locales exactos, la magnitud y la visibilidad desde tu calle requieren efemérides oficiales (p. ej. NASA/IMCCE). Seguridad ocular: nunca mires el Sol sin gafas de eclipse certificadas — las gafas de sol comunes no protegen.",certified_glasses:"Usa gafas de eclipse certificadas (ISO 12312-2) en toda fase solar, excepto la breve totalidad.",never_direct:"Nunca mires directamente el Sol, ni con prismáticos, telescopios o cámaras sin filtro solar adecuado.",no_sunglasses:"Las gafas de sol comunes, el vidrio ahumado y los negativos NO protegen.",supervise_children:"Supervisa a los niños y revisa arañazos o daños en las gafas antes de usarlas.",check_filter:"Inspecciona los filtros; ante la duda, usa un proyector pinhole.",naked_eye_safe:"Los eclipses lunares son seguros a simple vista — sin gafas.",dark_sky:"Elige un lugar oscuro, lejos de farolas, para la Luna rojo cobre más bonita.",binoculars_ok:"Los prismáticos y telescopios pequeños son seguros y geniales para el detalle lunar.",dress_warm:"Abrígate: la totalidad puede durar más de una hora.",solarwarn:"Eclipse solar — la protección ocular es obligatoria.",lunarwarn:"Eclipse lunar — seguro a simple vista.",err:"No se pudo cargar el plan.",upcoming:"en camino en el catálogo"}};
let lang=localStorage.getItem("ara1403-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0,kind="all";
function stage(){const v=+document.getElementById("slide").value;
 document.getElementById("cov").textContent=v;
 document.getElementById("moon").style.left=(50+(100-v)*0.34)+"%";
 document.getElementById("stagehint").textContent=v>=92?I18N[lang].totalstage:I18N[lang].partialstage;}
function render(){const t=I18N[lang]; if(!data)return;
 document.getElementById("summary").textContent=data.count+" "+t.upcoming+" · "+data.solar+" "+t.solar+" · "+data.lunar+" "+t.lunar;
 document.getElementById("grid").innerHTML=data.eclipses.map((e,i)=>
  '<article class="ev '+e.kind+(i===sel?" sel":"")+'" data-i="'+i+'"><span class="tag">'+t[e.kind]+'</span><span class="tag">'+t[e.type]+'</span><b>'+e.days_until+'</b><small>'+(e.days_until===0?t.today:t.days)+'</small><strong>'+e.date+'</strong><small>'+e.region+'</small></article>').join("");
 document.querySelectorAll("[data-i]").forEach(el=>el.onclick=()=>{sel=+el.dataset.i;render();});
 const e=data.eclipses[sel]; if(!e)return;
 document.getElementById("safetytitle").textContent=e.date+" · "+(e.kind==="solar"?t.solarwarn:t.lunarwarn);
 document.getElementById("checklist").innerHTML=e.safety.map(k=>"<li>"+t[k]+"</li>").join("");
 document.getElementById("sarosnext").textContent=t.sarosnext+" "+e.saros_next;}
async function load(){try{const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},
 body:JSON.stringify({from:document.getElementById("from").value||"2026-12-18",kind:kind})});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render();}
 catch(e){document.getElementById("summary").textContent=I18N[lang].err;}}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 document.querySelectorAll("[data-kind]").forEach(b=>b.textContent=I18N[lang][b.dataset.kind]);
 stage(); render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1403-lang",lang);apply();});
document.querySelectorAll("[data-kind]").forEach(b=>b.onclick=()=>{kind=b.dataset.kind;
 document.querySelectorAll("[data-kind]").forEach(x=>x.classList.toggle("on",x===b));load();});
document.getElementById("from").onchange=load;
document.getElementById("slide").oninput=stage;
apply(); load();
</script></body></html>
"#;
