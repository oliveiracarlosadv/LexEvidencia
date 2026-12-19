export interface Estado {
  versao: string
  sistema: string
  tem_usuarios: boolean
  sessao: boolean
  /** Usuários ativos. Com um só, o aplicativo abre direto. */
  usuarios: { id: string; nome: string; orgao: string; registro: string; uf: string }[]
  pasta: string | null
  pasta_acessivel: boolean
  configuracoes: Record<string, string>
  /** Pasta dos dados que não foi encontrada ao abrir. */
  pasta_ausente: { caminho: string; motivo: string } | null
}
export interface Perfil {
  id: string
  nome: string
  profissao: string
  registro: string
  orgao: string
  uf: string
  email: string
  papel: 'administrador' | 'profissional'
  cpf: string | null
  cpf_mascarado: string
  telefone: string | null
}
export interface Resumo {
  id: string
  criada_local: string
  tipo: string
  url: string | null
  dominio: string | null
  titulo: string | null
  usuario: string
  cliente: string
  processo: string
  descricao: string
  imagem: string | null
  ip: string | null
  excluida_em: string | null
}
export interface Arquivo {
  id: string
  categoria: 'original' | 'derivado' | 'documento' | 'relatorio'
  nome: string
  formato: string
  tamanho: number
  sha256: string
  criado_em: string
  largura: number | null
  altura: number | null
  descricao: string
}
export interface Evidencia extends Resumo {
  observacoes: string
  // Estrutura definida pelo núcleo (esquema lex-evidencia/1).
  metadados: any
  metadados_sha256: string
  arquivos: Arquivo[]
  verificacoes: { quando: string; usuario: string; integra: boolean; detalhe: string }[]
  alteracoes: { quando: string; usuario: string; campo: string; anterior: string; novo: string }[]
}
export interface Atividade {
  seq: number
  quando: string
  usuario: string
  acao: string
  alvo: string
  detalhe: string
}
export interface Escritorio {
  nome: string
  /** CNPJ ou, para quem atua sem CNPJ, CPF. */
  cnpj: string
  oab: string
  endereco: string
  telefone: string
  email: string
  site: string
  cor_primaria: string
  cor_secundaria: string
  logo: string | null
}
export interface Cliente {
  id: string
  nome: string
  documento: string
  telefone: string
  email: string
  endereco: string
  observacoes: string
  responsavel: string
  evidencias: number
}
