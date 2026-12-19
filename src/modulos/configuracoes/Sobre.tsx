import { Botao, useAcao } from '../../componentes/base'
import { Marca } from '../../componentes/marca'
import { api } from '../../servicos/nucleo'
import type { PropsConfig } from './Configuracoes'

export function Sobre({ estado }: PropsConfig) {
  const { executar } = useAcao()
  const abrir = (site: string) => () => executar('site', () => api('abrir_site', { site }))
  return (
    <div className="pilha estreita sobre">
      <Marca />
      <p>Versão {estado.versao}</p>
      <p>O Lex Evidencia captura, documenta e preserva evidências digitais. Os arquivos ficam na pasta que você escolhe e não passam por servidores da Lex Tecnologias.</p>
      <h2>Limites</h2>
      <p>O hash comprova que o arquivo não mudou depois da captura. Ele não comprova a autoria do conteúdo nem substitui ata notarial ou perícia, quando exigidas.</p>
      <h2>Lex Tecnologias</h2>
      <p>Tecnologia de advogado para advogado. Projeto criado por Carlos Alexandre Albuquerque Oliveira, advogado em Belém, no Pará.</p>
      <h2>Código aberto</h2>
      <p>Distribuído sob a licença MIT, gratuito e sem garantias.</p>
      <div className="acoes">
        <Botao onClick={abrir('repositorio')}>Ver código-fonte</Botao>
        <Botao onClick={abrir('licenca')}>Licença</Botao>
        <Botao onClick={abrir('terceiros')}>Licenças de terceiros</Botao>
      </div>
    </div>
  )
}
