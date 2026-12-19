// Modelo do relatório. Todo o conteúdo chega como dado em dados.json, nunca como código.
#let d = json("/dados.json")
#let cor = rgb(d.escritorio.cor_primaria)
#let apoio = rgb(d.escritorio.cor_secundaria)
#let tinta = rgb("#1c211b")
#let suave = rgb("#5a6257")
#let linha = rgb("#d5dad2")

#set document(title: d.titulo, author: d.emitido_por, date: auto)
#set text(font: "IBM Plex Sans", size: 9.5pt, fill: tinta, lang: "pt", region: "BR")
#set par(leading: 0.62em, spacing: 0.9em)
#show strong: it => text(font: ("IBM Plex Sans SmBld", "IBM Plex Sans"), weight: 600, it.body)
#show raw: set text(font: "IBM Plex Mono", size: 8.5pt)
#show heading: set text(font: "IBM Plex Serif", fill: cor, weight: 600)
#show heading.where(level: 1): set text(size: 19pt)
#show heading.where(level: 2): it => block(above: 1.7em, below: 0.8em, sticky: true)[
  #set text(size: 12pt)
  #it.body
]

// Permite quebrar URLs e hashes longos em qualquer ponto.
#let quebravel(t) = t.split(" ").map(p => if p.len() > 36 { p.clusters().join(sym.zws) } else { p }).join(" ")
#let ou(v) = if v == none or v == "" { text(fill: suave)[Não coletado] } else { v }

#let ficha(itens) = table(
  columns: (4.6cm, 1fr),
  stroke: (x, y) => (bottom: 0.5pt + linha),
  inset: (x: 0pt, y: 5pt),
  ..itens.map(i => (
    text(fill: suave, i.at(0)),
    if i.at(1) == none or i.at(1) == "" { ou(none) } else if i.at(2, default: "") == "mono" { raw(quebravel(i.at(1))) } else if i.at(2, default: "") == "longo" { quebravel(i.at(1)) } else { i.at(1) },
  )).flatten()
)

#let contato = (d.escritorio.endereco, d.escritorio.telefone, d.escritorio.email, d.escritorio.site).filter(x => x != "").join("  ·  ")

#for (n, e) in d.evidencias.enumerate() [
  #set page(
    paper: "a4",
    margin: (x: 2cm, top: 2cm, bottom: 2.1cm),
    footer: context [
      #set text(size: 7.5pt, fill: suave)
      #line(length: 100%, stroke: 0.5pt + linha)
      #grid(columns: (1fr, auto), [#e.id  ·  Gerado pelo Lex Evidencia #d.versao em #d.emitido_em],
        [Página #counter(page).display() de #counter(page).final().first()])
    ],
  )

  #grid(columns: (auto, 1fr), column-gutter: if d.logo != none { 14pt } else { 0pt }, align: horizon,
    if d.logo != none { box(width: 3.6cm, height: 1.7cm, align(left + horizon, image(d.logo, width: 3.6cm, height: 1.7cm, fit: "contain", alt: "Logotipo do escritório"))) },
    [
      #text(size: 12pt)[*#d.escritorio.nome*]
      #if d.escritorio.cnpj != "" [ \ #text(size: 8.5pt, fill: suave)[CNPJ #d.escritorio.cnpj]]
      #if contato != none and contato != "" [ \ #text(size: 8.5pt, fill: suave, contato)]
    ])
  #v(4pt)
  #line(length: 100%, stroke: 1.5pt + apoio)
  #v(10pt)

  = Relatório de evidência digital
  #v(2pt)
  #raw(e.id)
  #h(8pt)
  #text(fill: suave)[#e.tipo]

  #if not e.integridade.integra [
    #block(width: 100%, inset: 10pt, stroke: 1.5pt + rgb("#b3261e"))[
      #text(fill: rgb("#b3261e"))[*Atenção: a integridade não foi confirmada.*] \
      Na emissão deste relatório, a conferência encontrou: #e.integridade.detalhe.
    ]
  ]

  #if e.descricao != "" [
    == Descrição
    #e.descricao
  ]

  == Conteúdo capturado
  #ficha(e.conteudo)

  == Profissional responsável pela coleta
  #ficha(e.responsavel)

  == Conexão
  #ficha(e.conexao)
  #text(size: 8.5pt, fill: suave)[O IP público identifica a conexão usada por quem fez a captura. Ele não é o endereço do servidor que hospeda a página e não identifica quem publicou o conteúdo.]

  == Equipamento e navegador
  #ficha(e.equipamento)

  == Arquivos originais e SHA-256
  #for a in e.originais [
    #block(breakable: false, width: 100%, inset: (y: 6pt), stroke: (bottom: 0.5pt + linha))[
      *#a.nome* #h(6pt) #text(fill: suave, a.info) \
      #raw(quebravel(a.sha256))
    ]
  ]
  #block(breakable: false, width: 100%, inset: (y: 6pt), stroke: (bottom: 0.5pt + linha))[
    *metadados.json* #h(6pt) #text(fill: suave)[dados técnicos da captura] \
    #raw(quebravel(e.metadados_sha256))
  ]
  #v(4pt)
  #if e.integridade.integra [Integridade conferida em #e.integridade.quando: todos os arquivos correspondem aos hashes registrados na captura.]

  #if e.derivados.len() > 0 [
    == Versões derivadas e documentos anexos
    Estes arquivos foram acrescentados depois da captura e não são originais.
    #for a in e.derivados [
      #block(breakable: false, width: 100%, inset: (y: 6pt), stroke: (bottom: 0.5pt + linha))[
        *#a.nome* #h(6pt) #text(fill: suave, a.info) \
        #raw(quebravel(a.sha256))
      ]
    ]
  ]

  == Procedimento de coleta
  #for p in e.procedimento [+ #p]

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

  #v(1.6cm)
  #block(breakable: false, width: 8cm)[
    #line(length: 100%, stroke: 0.6pt + tinta)
    #e.assinatura.nome \
    #text(fill: suave, e.assinatura.registro)
  ]

  #for (i, g) in e.imagens.enumerate() [
    #pagebreak()
    #if i == 0 [== Imagem original]
    #text(size: 8.5pt, fill: suave, g.legenda)
    #v(2pt)
    #align(center, block(stroke: 0.5pt + linha, image(g.arquivo, width: calc.min(17, g.largura / 110 * 2.54) * 1cm, alt: g.legenda)))
  ]
  #if n + 1 < d.evidencias.len() { pagebreak(weak: true) }
]
