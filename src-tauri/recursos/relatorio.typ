// Modelo do relatório. Todo o conteúdo chega como dado em dados.json, nunca como código.
// Padrão: A4, margens de 3 cm (esquerda e superior) e 2 cm (direita e inferior), corpo 12 justificado.
#let d = json("/dados.json")
#let cor = rgb(d.escritorio.cor_primaria)
#let apoio = rgb(d.escritorio.cor_secundaria)
#let tinta = rgb("#1c211b")
#let suave = rgb("#4d554b")
#let linha = rgb("#c9cfc5")

#set document(title: d.titulo, author: d.emitido_por, date: auto)
#set text(font: "IBM Plex Sans", size: 12pt, fill: tinta, lang: "pt", region: "BR", hyphenate: false, overhang: false)
#set par(justify: true, leading: 0.8em, spacing: 1.1em)
#show strong: it => text(font: ("IBM Plex Sans SmBld", "IBM Plex Sans"), weight: 600, it.body)
#show raw: set text(font: "IBM Plex Mono", size: 10pt)
#show heading: set text(font: ("IBM Plex Sans SmBld", "IBM Plex Sans"), weight: 600)
#let secao = counter("secao")
#show heading.where(level: 1): it => secao.update(0) + align(center, block(above: 0.5cm, below: 0.45cm, text(size: 14pt, fill: cor, upper(it.body))))
#show heading.where(level: 2): it => block(above: 1.9em, below: 1em, sticky: true, text(size: 12pt, fill: cor)[
  #secao.step() #context secao.display() #h(4pt) #upper(it.body)
])
#set enum(spacing: 0.9em)
#set list(spacing: 0.9em)

// URLs quebram depois de um separador; só trechos sem separador quebram em qualquer ponto.
#let quebravel(t, minimo: 24) = t.split(" ").map(palavra => {
  if palavra.len() <= minimo { return palavra }
  palavra
    .replace(regex("//|[/?&=_%#;+-]"), m => m.text + sym.zws)
    .split(sym.zws)
    .map(p => if p.len() > 40 { p.clusters().join(sym.zws) } else { p })
    .join(sym.zws)
}).join(" ")
#let ou(v) = if v == none or v == "" { text(fill: suave)[Não coletado] } else { v }

// A ficha fica inteira na mesma página, exceto quando um valor é longo demais para isso.
#let ficha(itens) = block(width: 100%, breakable: itens.any(i => i.at(1) != none and i.at(1).len() > 600))[
  #set par(leading: 0.6em)
  #table(
    columns: (5.9cm, 1fr),
    stroke: (x, y) => (top: if y == 0 { 0.5pt + linha }, bottom: 0.5pt + linha),
    inset: (x: 4pt, y: 6pt),
    ..itens.map(i => (
      text(fill: suave, i.at(0)),
      if i.at(1) == none or i.at(1) == "" { ou(none) } else if i.at(2, default: "") == "longo" { quebravel(i.at(1), minimo: 8) } else { i.at(1) },
    )).flatten()
  )
]

#let arquivo(nome, info, hash) = block(breakable: false, width: 100%, inset: (x: 4pt, y: 7pt), stroke: (bottom: 0.5pt + linha))[
  #set par(leading: 0.6em)
  *#quebravel(nome)* \
  #text(size: 10pt, fill: suave, info) \
  #raw(hash)
]

#let contato = (d.escritorio.telefone, d.escritorio.email, d.escritorio.site).filter(x => x != "").join("  ·  ")

// Só aparecem os campos cadastrados. Sem escritório, o cabeçalho identifica o profissional.
#let timbre(e) = {
  set par(leading: 0.5em, spacing: 0.5em)
  grid(columns: (auto, 1fr), column-gutter: if d.logo != none { 14pt } else { 0pt }, align: horizon,
    if d.logo != none { box(width: 3.6cm, height: 1.6cm, align(left + horizon, image(d.logo, width: 3.6cm, height: 1.6cm, fit: "contain", alt: "Logotipo do escritório"))) },
    [
      #let registro = if d.escritorio.nome == "" { e.assinatura.registro } else { (d.escritorio.documento, d.escritorio.oab).filter(x => x != "").join("  ·  ") }
      *#if d.escritorio.nome == "" { e.assinatura.nome } else { d.escritorio.nome }*
      #if registro != none [ \ #text(size: 10pt, fill: suave, registro)]
      #if d.escritorio.endereco != "" [ \ #text(size: 10pt, fill: suave, d.escritorio.endereco)]
      #if contato != none and contato != "" [ \ #text(size: 10pt, fill: suave, contato)]
    ])
  v(5pt)
  line(length: 100%, stroke: 1.5pt + apoio)
}

#let identificacao(e) = {
  set text(size: 10pt)
  set par(leading: 0.5em)
  let r(t) = text(fill: suave, t)
  table(
    columns: (auto, 1fr, auto, 1fr),
    stroke: 0.5pt + linha,
    inset: (x: 5pt, y: 5pt),
    r[Identificador], raw(e.id), r[Coleta], e.coleta.split(" (").join([ \ (]),
    r[Processo], e.processo, r[Cliente], e.cliente,
    r[Tipo], e.tipo, r[Responsável], e.assinatura.nome,
    r[Motivo], table.cell(colspan: 3, e.motivo),
  )
}

#let legenda(i, g) = {
  set text(size: 10pt)
  set par(leading: 0.5em)
  align(center)[*#g.rotulo* – #g.legenda]
}
// Tamanho natural a 110 pontos por polegada, limitado à largura do texto.
#let largura(g) = calc.min(16, g.largura / 110 * 2.54) * 1cm
#let altura(g) = largura(g) * g.altura / g.largura
#let figura(i, g, w) = {
  legenda(i, g)
  v(5pt, weak: true)
  align(center, box(stroke: 0.5pt + linha, image(g.arquivo, width: w, alt: g.legenda)))
}

#for (n, e) in d.evidencias.enumerate() [
  #set page(
    paper: "a4",
    margin: (left: 3cm, top: 3cm, right: 2cm, bottom: 2cm),
    header: context {
      let inicio = query(<inicio>).any(m => m.location().page() == here().page())
      if not inicio {
        set text(size: 10pt, fill: suave)
        grid(columns: (1fr, auto), column-gutter: 12pt, if d.escritorio.nome == "" { e.assinatura.nome } else { d.escritorio.nome }, raw(e.id))
        v(-5pt)
        line(length: 100%, stroke: 0.5pt + linha)
      }
    },
    footer-descent: 25%,
    footer: context {
      set text(size: 9pt, fill: suave)
      line(length: 100%, stroke: 0.5pt + linha)
      v(-5pt)
      grid(columns: (1fr, auto), [Lex Evidencia #d.versao, emitido em #d.emitido_em],
        [Página #counter(page).display() de #counter(page).final().first()])
    },
  )

  #metadata(none) <inicio>
  #timbre(e)

  = Relatório técnico de evidência digital

  #identificacao(e)

  #if not e.integridade.integra [
    #block(width: 100%, inset: 10pt, stroke: 1.5pt + rgb("#b3261e"))[
      #text(fill: rgb("#b3261e"))[*Atenção: a integridade não foi confirmada.*] \
      Na emissão deste relatório, a conferência encontrou: #e.integridade.detalhe.
    ]
  ]

  // Cada captura fica inteira em uma só página. A primeira divide a página inicial com o cabeçalho.
  // Se for alta demais para isso, ganha uma página própria, e os dados da captura vêm antes.
  #let alta = e.imagens.len() > 0 and altura(e.imagens.first()) > 15cm
  #if alta [
    == Dados da captura
    #ficha(e.conteudo)
    #pagebreak()
  ]

  == Conteúdo capturado
  #for (i, g) in e.imagens.enumerate() {
    if (i == 0 and altura(g) > 9cm) or altura(g) > 21cm {
      if i > 0 { pagebreak(weak: true) }
      // Ocupa o restante da página, reduzindo a imagem se for preciso.
      block(height: 1fr, width: 100%, layout(s => {
        let livre = s.height - 1.4cm
        figura(i, g, calc.min(largura(g), livre * g.largura / g.altura))
      }))
      pagebreak(weak: true)
    } else {
      block(breakable: false, width: 100%, figura(i, g, largura(g)))
    }
  }
  #if e.omitidas > 0 [As ampliações não repetem #if e.omitidas == 1 [um trecho] else [#e.omitidas trechos] sem conteúdo visível. A Figura 1 mostra a página inteira, inclusive esses espaços.]
  #if e.imagens.len() == 0 [A imagem original não pôde ser lida na emissão deste relatório.]

  #if e.motivo_completo != "" [
    == Motivo ou descrição
    #e.motivo_completo
  ]

  #if not alta [
    == Dados da captura
    #ficha(e.conteudo)
  ]

  == Profissional responsável pela coleta
  #ficha(e.responsavel)

  == Conexão
  #ficha(e.conexao)
  O IP público identifica a conexão usada por quem fez a captura. Ele não é o endereço do servidor que hospeda a página e não identifica quem publicou o conteúdo.

  == Equipamento e navegador
  #ficha(e.equipamento)

  == Arquivos originais e hashes SHA-256
  #for a in e.originais { arquivo(a.nome, a.info, a.sha256) }
  #arquivo("metadados.json", "Dados técnicos da captura", e.metadados_sha256)
  #if e.integridade.integra [Integridade conferida em #e.integridade.quando. Todos os arquivos correspondem aos hashes registrados na captura.]

  #if e.derivados.len() > 0 [
    == Versões derivadas e documentos anexos
    Estes arquivos foram acrescentados depois da captura e não são originais.
    #for a in e.derivados { arquivo(a.nome, a.info, a.sha256) }
  ]

  == Procedimento de coleta
  #for p in e.procedimento [+ #p]

  == Cadeia de custódia
  Operações registradas no aplicativo, com data, responsável e descrição. O histórico é encadeado por hash, o que permite detectar alteração ou remoção de registros.
  #{
    set text(size: 10pt)
    set par(leading: 0.5em)
    table(
      columns: (5.5cm, 3.7cm, 1fr),
      stroke: (x, y) => (top: if y == 0 { 0.5pt + linha }, bottom: 0.5pt + linha),
      inset: (x: 4pt, y: 5pt),
      table.header([*Data e horário*], [*Responsável*], [*Operação*]),
      ..e.custodia.map(l => (l.at(0).replace("-", sym.hyph.nobreak), quebravel(l.at(1)), quebravel(l.at(2)))).flatten()
    )
  }

  == Conferência independente
  A parte contrária, o perito ou o juízo pode repetir a conferência sem usar o Lex Evidencia:
  + Receba os arquivos originais listados neste relatório, com metadados.json. O aplicativo exporta todos em um único arquivo ZIP.
  + Calcule o hash de cada arquivo. No Windows, use no PowerShell o primeiro comando abaixo. No macOS e no Linux, use o segundo no terminal.
    #block(above: 0.8em, below: 0.8em, raw(block: true, "Get-FileHash arquivo -Algorithm SHA256\nshasum -a 256 arquivo"))
  + Compare o resultado com o hash impresso neste relatório. Qualquer diferença indica que o arquivo não é o mesmo.

  #if e.observacoes != "" [
    == Observações do profissional
    #e.observacoes
  ]

  == Informações não coletadas
  #if e.nao_coletados.len() == 0 [Todas as informações previstas para este tipo de captura foram obtidas.] else [
    #for i in e.nao_coletados [- *#i.campo:* #i.motivo]
  ]

  == Limitações técnicas
  #for l in d.limitacoes [- #l]

  == Referências normativas
  #for l in d.referencias [- #l]

  #block(breakable: false, width: 100%, above: 1.9em)[
    == Emissão
    Relatório emitido em #d.emitido_em por #d.emitido_por, com o Lex Evidencia #d.versao.
    #v(1.8cm)
    #align(center, block(width: 9cm)[
      #line(length: 100%, stroke: 0.6pt + tinta)
      #e.assinatura.nome \
      #text(size: 10pt, fill: suave, e.assinatura.registro)
    ])
  ]
  #if n + 1 < d.evidencias.len() { pagebreak(weak: true) }
]
