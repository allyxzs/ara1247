//! Trilingual page for ARA 1247 (EN default, PT, ES): turquoise scoreboard.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1247 — Supplier Scoreboard</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#134e4a,transparent),radial-gradient(820px 520px at 112% 112%,#083344,transparent),#031614;color:#ecfdf5}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(94,234,212,.25);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ccfbf1;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#2dd4bf,#22d3ee);color:#04211d}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px;letter-spacing:-.02em}.sub{color:#a7d8cf;max-width:760px;line-height:1.55}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:14px;margin-top:20px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(94,234,212,.22);border-radius:24px;padding:18px;backdrop-filter:blur(14px)}
.kpi small{display:block;color:#5eead4;font-weight:800;letter-spacing:.08em;text-transform:uppercase;font-size:12px}
.kpi b{font-size:clamp(34px,5vw,48px);display:block;margin-top:6px}
.kpi span{color:#a7d8cf;font-size:14px;overflow-wrap:anywhere}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(94,234,212,.22);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.filters{display:flex;flex-wrap:wrap;gap:8px;margin:12px 0 4px}
.filters button{border:1px solid rgba(94,234,212,.35);border-radius:999px;padding:8px 16px;background:transparent;color:#ccfbf1;font-weight:700;cursor:pointer}
.filters button.on{background:linear-gradient(90deg,#2dd4bf,#22d3ee);color:#04211d;border-color:transparent}
.row{display:flex;flex-wrap:wrap;gap:12px;align-items:center;padding:14px 16px;border-radius:20px;background:rgba(255,255,255,.05);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#2dd4bf;box-shadow:0 0 18px rgba(45,212,191,.35)}
.rank{width:44px;height:44px;flex:0 0 44px;border-radius:50%;display:grid;place-items:center;font-weight:900;font-size:19px;background:rgba(255,255,255,.09);border:2px solid rgba(94,234,212,.4)}
.row:nth-child(1) .rank{background:linear-gradient(135deg,#2dd4bf,#22d3ee);color:#04211d}
.who{flex:1 1 170px;min-width:0}.who strong{display:block;font-size:18px;overflow-wrap:anywhere}.who span{color:#a7d8cf;font-size:13px}
.track{position:relative;flex:2 1 220px;min-width:180px;height:16px;border-radius:99px;background:rgba(255,255,255,.13)}
.track i{position:absolute;inset:0 auto 0 0;border-radius:99px;background:linear-gradient(90deg,#14b8a6,#2dd4bf,#22d3ee)}
.track em{position:absolute;top:-5px;width:4px;height:26px;border-radius:2px;background:#fff}
.big{font-size:32px;font-weight:900;min-width:92px;text-align:right}
.tag{border-radius:999px;padding:6px 12px;font-size:13px;font-weight:800;white-space:nowrap}
.tag.met{background:rgba(45,212,191,.2);color:#5eead4;border:1px solid #2dd4bf}
.tag.miss{background:rgba(251,113,133,.16);color:#fda4af;border:1px solid #fb7185}
.trend{font-weight:800;white-space:nowrap}.trend.up{color:#5eead4}.trend.down{color:#fda4af}.trend.flat{color:#a7d8cf}
.hero{display:flex;flex-wrap:wrap;gap:24px;align-items:center}
.ring{width:190px;height:190px;flex:0 0 190px;border-radius:50%;display:grid;place-items:center}
.ring>div{width:148px;height:148px;border-radius:50%;background:#06231f;display:grid;place-items:center;text-align:center;padding:10px}
.ring b{font-size:42px;display:block}.ring span{color:#a7d8cf;font-size:13px}
.dims{flex:1 1 300px;min-width:0}.dim{margin-top:12px}.dim label{display:flex;flex-wrap:wrap;justify-content:space-between;gap:8px;color:#ccfbf1;font-weight:700}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.13);margin-top:6px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#14b8a6,#22d3ee)}
.action{margin-top:16px;padding:14px 16px;border-radius:16px;background:rgba(45,212,191,.12);border:1px solid rgba(94,234,212,.35);line-height:1.5}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(94,234,212,.3);background:#041b18;color:#ecfdf5;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#2dd4bf,#22d3ee);color:#04211d;cursor:pointer;margin-top:12px}
.note{color:#a7d8cf;font-size:14px;line-height:1.55;margin-top:16px}
@media(max-width:560px){.big{text-align:left}.ring{margin:auto}}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1247</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="kpis" id="kpis"></section>
<section class="card"><h2 data-i18n="selected"></h2><div class="hero" id="hero"></div></section>
<section class="card"><h2 data-i18n="scoreboard"></h2>
<div class="filters" id="filters"></div><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Supplier Scoreboard",subtitle:"Supplier numbers and goals on one turquoise scoreboard: composite score, goals met or missing, trend and ranking — private and offline.",kpi_mean:"Mean composite",kpi_met:"Goals met",kpi_missing:"Goals missing",kpi_orders:"Orders tracked",scoreboard:"Scoreboard ranking",filter_all:"All suppliers",filter_met:"Goal met",filter_missing:"Goal missing",filter_risk:"At risk",selected:"Selected supplier",composite:"composite",target:"goal",met:"goal met",missing:"missing",points_short:"pts",trend_up:"rising",trend_down:"falling",trend_flat:"flat",vs_previous:"vs previous period",orders:"orders",quality:"Quality",delivery:"Delivery",price:"Price",service:"Service",elite:"elite",strong:"strong",watch:"watch",at_risk:"at risk",weakest:"Weakest dimension",next_action:"Next action",audit_quality:"Audit quality and agree a corrective plan",fix_delivery:"Fix delivery: root-cause late orders and set a recovery date",renegotiate_price:"Renegotiate price or benchmark alternatives",service_review:"Review service responsiveness with the supplier",try:"Score your suppliers",tryhint:"Paste JSON like the example ({\"suppliers\":[...]}) with 0–100 scores, a target and the previous composite, and score locally.",analyze:"Score suppliers",ok:"Scoreboard updated.",err:"Invalid JSON or scores.",limits:"Honest limits: the numbers depend entirely on the data you enter and on the fixed weights (quality 35%, delivery 30%, price 20%, service 15%). This panel organizes supplier numbers and goals; it does not replace professional procurement evaluation, audits or contract review.",best:"best",worst:"worst"},
pt:{title:"Painel de Fornecedores",subtitle:"Números e metas de fornecedores num placar turquesa: score composto, metas atingidas ou faltando, tendência e ranking — privado e offline.",kpi_mean:"Score médio",kpi_met:"Metas atingidas",kpi_missing:"Metas faltando",kpi_orders:"Pedidos acompanhados",scoreboard:"Ranking do placar",filter_all:"Todos os fornecedores",filter_met:"Meta atingida",filter_missing:"Meta faltando",filter_risk:"Em risco",selected:"Fornecedor selecionado",composite:"composto",target:"meta",met:"meta atingida",missing:"faltam",points_short:"pts",trend_up:"subindo",trend_down:"caindo",trend_flat:"estável",vs_previous:"vs período anterior",orders:"pedidos",quality:"Qualidade",delivery:"Entrega",price:"Preço",service:"Atendimento",elite:"elite",strong:"forte",watch:"atenção",at_risk:"em risco",weakest:"Dimensão mais fraca",next_action:"Próxima ação",audit_quality:"Auditar a qualidade e combinar plano corretivo",fix_delivery:"Corrigir a entrega: causa dos atrasos e data de recuperação",renegotiate_price:"Renegociar preço ou comparar alternativas",service_review:"Revisar a resposta do atendimento com o fornecedor",try:"Pontue seus fornecedores",tryhint:"Cole JSON como o exemplo ({\"suppliers\":[...]}) com notas 0–100, uma meta e o composto anterior, e pontue localmente.",analyze:"Pontuar fornecedores",ok:"Placar atualizado.",err:"JSON ou notas inválidas.",limits:"Limites honestos: os números dependem totalmente dos dados que você insere e dos pesos fixos (qualidade 35%, entrega 30%, preço 20%, atendimento 15%). Este painel organiza números e metas de fornecedores; não substitui avaliação profissional de compras, auditorias nem revisão de contratos.",best:"melhor",worst:"pior"},
es:{title:"Panel de Proveedores",subtitle:"Números y metas de proveedores en un marcador turquesa: puntuación compuesta, metas cumplidas o pendientes, tendencia y ranking — privado y sin conexión.",kpi_mean:"Compuesto medio",kpi_met:"Metas cumplidas",kpi_missing:"Metas pendientes",kpi_orders:"Pedidos seguidos",scoreboard:"Ranking del marcador",filter_all:"Todos los proveedores",filter_met:"Meta cumplida",filter_missing:"Meta pendiente",filter_risk:"En riesgo",selected:"Proveedor seleccionado",composite:"compuesto",target:"meta",met:"meta cumplida",missing:"faltan",points_short:"pts",trend_up:"subiendo",trend_down:"bajando",trend_flat:"estable",vs_previous:"vs período anterior",orders:"pedidos",quality:"Calidad",delivery:"Entrega",price:"Precio",service:"Servicio",elite:"élite",strong:"fuerte",watch:"vigilar",at_risk:"en riesgo",weakest:"Dimensión más débil",next_action:"Siguiente acción",audit_quality:"Auditar la calidad y acordar un plan correctivo",fix_delivery:"Corregir la entrega: causa de los retrasos y fecha de recuperación",renegotiate_price:"Renegociar el precio o comparar alternativas",service_review:"Revisar la respuesta del servicio con el proveedor",try:"Puntúa a tus proveedores",tryhint:"Pega JSON como el ejemplo ({\"suppliers\":[...]}) con notas 0–100, una meta y el compuesto anterior, y puntúa localmente.",analyze:"Puntuar proveedores",ok:"Marcador actualizado.",err:"JSON o notas no válidas.",limits:"Límites honestos: los números dependen por completo de los datos que introduces y de los pesos fijos (calidad 35%, entrega 30%, precio 20%, servicio 15%). Este panel organiza números y metas de proveedores; no sustituye la evaluación profesional de compras, las auditorías ni la revisión de contratos.",best:"mejor",worst:"peor"}};
let lang=localStorage.getItem("ara1247-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0,filter="all";
const esc=s=>String(s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
const arrow=t=>t==="up"?"▲":t==="down"?"▼":"■";
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("kpis").innerHTML=
  '<div class="kpi"><small>'+t.kpi_mean+'</small><b>'+data.mean_composite.toFixed(2)+'</b><span>'+t.best+': '+esc(data.best)+'</span></div>'+
  '<div class="kpi"><small>'+t.kpi_met+'</small><b>'+data.goals_met+' / '+data.count+'</b><span>'+t.met+'</span></div>'+
  '<div class="kpi"><small>'+t.kpi_missing+'</small><b>'+data.goals_missing+'</b><span>'+t.worst+': '+esc(data.worst)+'</span></div>'+
  '<div class="kpi"><small>'+t.kpi_orders+'</small><b>'+data.total_orders+'</b><span>'+t.orders+'</span></div>';
 const a=data.ranking[sel];
 document.getElementById("hero").innerHTML=
  '<div class="ring" style="background:conic-gradient(#2dd4bf '+(a.composite*3.6)+'deg,rgba(255,255,255,.12) 0)"><div><div><b>'+a.composite.toFixed(1)+'</b><span>'+t.composite+' · '+t[a.grade]+'</span></div></div></div>'+
  '<div class="dims"><h3 style="margin:0">'+esc(a.supplier)+' <span class="tag '+(a.met?"met":"miss")+'">'+(a.met?t.met+" +"+a.gap.toFixed(2):t.missing+" "+a.missing.toFixed(2)+" "+t.points_short)+'</span></h3>'+
  '<p class="note" style="margin:8px 0 0">'+t.target+' '+a.target.toFixed(0)+' · <span class="trend '+a.trend+'">'+arrow(a.trend)+' '+(a.trend_delta>0?"+":"")+a.trend_delta.toFixed(2)+' '+t["trend_"+a.trend]+'</span> '+t.vs_previous+' · '+a.orders+' '+t.orders+'</p>'+
  ["quality","delivery","price","service"].map(k=>'<div class="dim"><label><span>'+t[k]+'</span><span>'+a[k].toFixed(0)+'</span></label><div class="bar"><i style="width:'+a[k]+'%"></i></div></div>').join("")+
  '<div class="action"><strong>'+t.weakest+': '+t[a.weakest]+'</strong><br>'+t.next_action+': '+t[a.next_action]+'</div></div>';
 document.getElementById("filters").innerHTML=["all","met","missing","risk"].map(f=>
  '<button data-f="'+f+'" class="'+(f===filter?"on":"")+'">'+t["filter_"+f]+'</button>').join("");
 document.querySelectorAll("[data-f]").forEach(b=>b.onclick=()=>{filter=b.dataset.f;render();});
 const visible=data.ranking.map((r,i)=>[r,i]).filter(([r])=>
  filter==="all"||(filter==="met"&&r.met)||(filter==="missing"&&!r.met)||(filter==="risk"&&r.grade==="at_risk"));
 document.getElementById("rows").innerHTML=visible.map(([r,i])=>
  '<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><div class="rank">'+(i+1)+'</div>'+
  '<div class="who"><strong>'+esc(r.supplier)+'</strong><span>'+t[r.grade]+' · '+t.target+' '+r.target.toFixed(0)+' · '+r.orders+' '+t.orders+'</span></div>'+
  '<div class="track"><i style="width:'+r.composite+'%"></i><em style="left:calc('+r.target+'% - 2px)"></em></div>'+
  '<span class="trend '+r.trend+'">'+arrow(r.trend)+' '+(r.trend_delta>0?"+":"")+r.trend_delta.toFixed(1)+'</span>'+
  '<span class="tag '+(r.met?"met":"miss")+'">'+(r.met?t.met:t.missing+" "+r.missing.toFixed(1)+" "+t.points_short)+'</span>'+
  '<div class="big">'+r.composite.toFixed(1)+'</div></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1247-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/score",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; filter="all"; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({suppliers:[{supplier:"Vetor Components",quality:94,delivery:91,price:82,service:88,target:88,previous:86.2,orders:184},{supplier:"Serra Plastics",quality:62,delivery:58,price:71,service:60,target:75,previous:71.3,orders:76}]},null,2);
apply();
</script></body></html>
"#;
