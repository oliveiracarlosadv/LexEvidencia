export const digitos = (s: string) => s.replace(/\D/g, '')

const aplicar = (valor: string, moldes: [RegExp, string][]) => moldes.reduce((v, [r, t]) => v.replace(r, t), valor)

export const mascaraCpf = (s: string) =>
  aplicar(digitos(s).slice(0, 11), [
    [/^(\d{3})(\d)/, '$1.$2'],
    [/^(\d{3}\.\d{3})(\d)/, '$1.$2'],
    [/(\d{3})(\d{1,2})$/, '$1-$2'],
  ])

export const mascaraCnpj = (s: string) =>
  aplicar(s.toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 14), [
    [/^(.{2})(.)/, '$1.$2'],
    [/^(.{6})(.)/, '$1.$2'],
    [/^(.{10})(.)/, '$1/$2'],
    [/^(.{15})(.)/, '$1-$2'],
  ])

/** Até 11 dígitos, formata como CPF; acima disso ou com letras, como CNPJ. */
export const mascaraDocumento = (s: string) => {
  const c = s.replace(/[^A-Za-z0-9]/g, '')
  return /^\d{0,11}$/.test(c) ? mascaraCpf(c) : mascaraCnpj(c)
}

export const mascaraTelefone = (s: string) => {
  const d = digitos(s).slice(0, 11)
  if (d.length < 3) return d
  const corte = d.length > 10 ? 7 : 6
  return `(${d.slice(0, 2)}) ${d.slice(2, corte)}${d.length > corte ? `-${d.slice(corte)}` : ''}`
}

/** Aplica o padrão do CNJ quando há exatamente 20 dígitos; outros formatos ficam como digitados. */
export const formatarProcesso = (s: string) => {
  const d = digitos(s)
  return d.length === 20 && /^[\d.\-\s]+$/.test(s)
    ? d.replace(/(\d{7})(\d{2})(\d{4})(\d)(\d{2})(\d{4})/, '$1-$2.$3.$4.$5.$6')
    : s.trim()
}

export const tamanho = (b: number | null | undefined) => {
  if (b == null) return 'indisponível'
  const u = ['B', 'KB', 'MB', 'GB', 'TB']
  let i = 0
  while (b >= 1024 && i < u.length - 1) {
    b /= 1024
    i++
  }
  return `${b.toLocaleString('pt-BR', { maximumFractionDigits: i ? 1 : 0 })} ${u[i]}`
}

export const dataHora = (iso: string | null | undefined) =>
  iso ? new Date(iso).toLocaleString('pt-BR', { dateStyle: 'short', timeStyle: 'short' }) : 'nunca'

/** Mostra o horário registrado na captura, sem converter para o fuso atual do computador. */
export const dataRegistrada = (iso: string) => {
  const m = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}:\d{2}:\d{2})/.exec(iso)
  return m ? `${m[3]}/${m[2]}/${m[1]} ${m[4]}` : iso
}

export const mesCurto = (aaaamm: string) => {
  const [a, m] = aaaamm.split('-')
  const n = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez'][Number(m) - 1]
  return `${n}/${a?.slice(2)}`
}

/** Completa os meses sem registro entre o primeiro e o último, para o gráfico não esconder intervalos. */
export const preencherMeses = (l: { nome: string; total: number }[]) => {
  const primeiro = l[0]
  const ultimo = l.at(-1)
  if (!primeiro || !ultimo) return []
  const mapa = new Map(l.map((x) => [x.nome, x.total]))
  const saida: { nome: string; total: number }[] = []
  let [a, m] = primeiro.nome.split('-').map(Number) as [number, number]
  for (;;) {
    const nome = `${a}-${String(m).padStart(2, '0')}`
    saida.push({ nome, total: mapa.get(nome) ?? 0 })
    if (nome >= ultimo.nome) return saida.slice(-12)
    if (++m > 12) {
      m = 1
      a++
    }
  }
}

export const TIPOS: Record<string, string> = {
  pagina: 'Página completa',
  pagina_visivel: 'Parte visível da página',
  tela: 'Tela inteira',
  janela: 'Janela',
  area: 'Área selecionada',
}

const ACOES: Record<string, string> = {
  'usuario.criado': 'Usuário criado',
  'usuario.ativar': 'Usuário ativado',
  'usuario.desativar': 'Usuário desativado',
  'usuario.administrador': 'Usuário tornado administrador',
  'usuario.profissional': 'Usuário tornado profissional',
  'usuario.redefinir_senha': 'Senha de usuário redefinida',
  'sessao.entrada': 'Entrada no sistema',
  'sessao.saida': 'Saída do sistema',
  'sessao.falha': 'Tentativa de entrada recusada',
  'perfil.atualizado': 'Perfil atualizado',
  'senha.alterada': 'Senha alterada',
  'senha.recuperada': 'Senha recuperada com o código',
  'recuperacao.renovada': 'Código de recuperação renovado',
  'cliente.cadastrado': 'Cliente cadastrado',
  'cliente.atualizado': 'Cadastro de cliente atualizado',
  'cliente.excluido': 'Cliente excluído',
  'armazenamento.banco_movido': 'Banco de dados levado para a pasta principal',
  'escritorio.atualizado': 'Escritório atualizado',
  'escritorio.logo_definido': 'Logotipo definido',
  'escritorio.logo_removido': 'Logotipo removido',
  'evidencia.registrada': 'Evidência registrada',
  'evidencia.falha': 'Falha ao registrar evidência',
  'evidencia.complementada': 'Informações complementares alteradas',
  'evidencia.lixeira': 'Evidência movida para a lixeira',
  'evidencia.recuperar': 'Evidência recuperada da lixeira',
  'evidencia.excluida_definitivamente': 'Evidência excluída definitivamente',
  'evidencia.exportada': 'Evidência exportada',
  'biblioteca.exportada': 'Lista exportada em CSV',
  'integridade.confirmada': 'Integridade confirmada',
  'integridade.falha': 'Falha de integridade',
  'arquivo.derivado': 'Versão anotada salva',
  'arquivo.documento': 'Documento anexado',
  'arquivo.relatorio': 'Relatório gerado',
  'relatorio.consolidado': 'Relatório consolidado gerado',
  'armazenamento.alterado': 'Pasta principal alterada',
  'configuracao.alterada': 'Configuração alterada',
  'backup.pasta': 'Pasta de backups alterada',
  'backup.concluido': 'Backup concluído',
  'backup.parcial': 'Backup parcial',
  'backup.falha': 'Falha no backup',
  'backup.restaurado': 'Backup restaurado',
  'dados_pessoais.exportados': 'Dados pessoais exportados',
}
export const acao = (a: string) => ACOES[a] ?? a
