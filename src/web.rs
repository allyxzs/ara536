//! UI-objeto do ARA 536: máquina de escrever com folha no rolo.

use crate::nucleo::{analisar, escapa_json, DEMO_TEXTO};

pub fn pagina() -> String {
    let a = analisar(DEMO_TEXTO);
    let teclas: String = ["QWERTYUIOP", "ASDFGHJKLÇ", "ZXCVBNM"]
        .iter()
        .map(|linha| {
            let botoes: String = linha
                .chars()
                .map(|c| format!("<button class=\"tecla\" data-letra=\"{c}\">{c}</button>"))
                .collect();
            format!("<div class=\"fileira\">{botoes}</div>")
        })
        .collect();
    let texto_demo = escapa_json(DEMO_TEXTO);
    format!(
        r##"<!DOCTYPE html><html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 536 — Escrita Criativa</title>
<style>
*{{box-sizing:border-box}}body{{margin:0;background:#3a332a;color:#2b2620;
font-family:'Courier New',Courier,monospace}}
.mesa{{max-width:900px;margin:0 auto;padding:24px 16px 44px}}
h1{{color:#f3ead8;font-size:29px;margin:0}}
.sub{{color:#cbbfa5;margin:6px 0 18px}}
.maquina{{background:linear-gradient(180deg,#4c4a44,#33312c);border-radius:18px;
padding:20px 26px 26px;box-shadow:0 22px 44px rgba(0,0,0,.55)}}
.rolo{{height:26px;background:linear-gradient(180deg,#222,#555,#222);
border-radius:13px;position:relative;margin:0 30px}}
.rolo::before,.rolo::after{{content:"";position:absolute;top:-6px;width:38px;height:38px;
border-radius:50%;background:radial-gradient(circle,#888 30%,#2b2b2b 70%)}}
.rolo::before{{left:-46px}}.rolo::after{{right:-46px}}
.folha{{background:#f7f0dd;margin:-4px 34px 0;padding:26px 34px 18px;min-height:300px;
box-shadow:0 8px 20px rgba(0,0,0,.4);transform:rotate(-.3deg)}}
.folha textarea{{width:100%;min-height:230px;border:0;background:transparent;resize:vertical;
font-family:inherit;font-size:16px;line-height:1.65;color:#2b2620;outline:none}}
.margem{{border-top:1px dashed #b3a582;padding-top:10px;font-size:14px;line-height:1.7}}
.fileira{{display:flex;justify-content:center;gap:7px;margin-top:9px}}
.tecla{{width:44px;height:44px;border-radius:50%;border:3px solid #191919;cursor:pointer;
background:radial-gradient(circle at 35% 30%,#f5eedd,#cfc3a6);font-family:inherit;
font-size:16px;box-shadow:0 3px 0 #191919}}
.tecla:active{{transform:translateY(3px);box-shadow:none}}
.espaco{{display:block;margin:12px auto 0;width:46%;height:34px;border-radius:8px;
border:3px solid #191919;background:#e8ddc2;font-family:inherit;cursor:pointer}}
.acoes{{display:flex;gap:12px;flex-wrap:wrap;margin-top:18px;justify-content:center}}
.acoes button{{background:#8c2f39;color:#f7f0dd;border:0;padding:11px 18px;border-radius:6px;
font-family:inherit;font-size:15px;cursor:pointer}}
.acoes input{{width:90px;padding:10px;border-radius:6px;border:0;font-family:inherit}}
.rodape{{color:#a99a7d;font-size:13px;margin-top:18px;text-align:center}}
</style></head><body><div class="mesa">
<h1>⌨ ARA 536 — Escrita Criativa</h1>
<p class="sub">Histórias, personagens e revisão na sua máquina — contagem e
estrutura de verdade, sem IA fingida e sem nuvem. Escreva na folha e tecle.</p>
<div class="maquina">
<div class="rolo"></div>
<div class="folha">
<textarea id="folha"></textarea>
<div class="margem" id="margem">Demo: {palavras} palavras · {frases} frases ·
legibilidade {legibilidade} ({nivel}) · diálogo {percentual}%</div>
</div>
{teclas}
<button class="espaco" id="espaco">espaço</button>
<div class="acoes">
<button id="analisar">Analisar a folha</button>
<input id="semente" type="number" value="13" aria-label="Semente do prompt">
<button id="prompt">Sortear prompt</button>
<button id="demo">Recarregar demo</button>
</div>
</div>
<p class="rodape">Tudo roda em 127.0.0.1:5360; o texto não sai desta máquina.</p>
</div>
<script>
const folha=document.getElementById('folha'), margem=document.getElementById('margem');
const demoTexto="{texto_demo}";
folha.value=demoTexto;
document.querySelectorAll('.tecla').forEach(t=>t.onclick=()=>{{
 folha.value+=t.dataset.letra.toLowerCase(); folha.focus();
}});
document.getElementById('espaco').onclick=()=>{{folha.value+=' ';folha.focus();}};
document.getElementById('demo').onclick=()=>{{folha.value=demoTexto;}};
document.getElementById('analisar').onclick=async()=>{{
 const r=await fetch('/api/analisar',{{method:'POST',
  headers:{{'Content-Type':'application/json'}},
  body:JSON.stringify({{texto:folha.value}})}});
 const d=await r.json();
 const rep=d.repetidas.map(x=>x.palavra+' ×'+x.vezes).join(', ')||'—';
 const per=d.personagens.map(x=>x.palavra+' ×'+x.vezes).join(', ')||'—';
 margem.textContent=d.palavras+' palavras · '+d.frases+' frases · '+d.paragrafos
  +' parágrafos · legibilidade '+d.legibilidade+' ('+d.nivel+') · diálogo '
  +d.percentual_dialogo+'% · leitura ~'+d.tempo_leitura_min+' min'
  +' | repetidas: '+rep+' | personagens: '+per;
}};
document.getElementById('prompt').onclick=async()=>{{
 const s=document.getElementById('semente').value||13;
 const r=await fetch('/api/prompt?semente='+encodeURIComponent(s));
 const d=await r.json();
 margem.textContent='Prompt (semente '+d.semente+'): '+d.prompt;
}};
</script></body></html>"##,
        palavras = a.palavras,
        frases = a.frases,
        legibilidade = a.legibilidade,
        nivel = a.nivel,
        percentual = a.percentual_dialogo,
        teclas = teclas,
        texto_demo = texto_demo,
    )
}
