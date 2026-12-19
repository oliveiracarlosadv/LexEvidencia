import { useAcao } from '../../componentes/base'
import { api } from '../../servicos/nucleo'
import type { PropsConfig } from './Configuracoes'

/** Lê e grava uma opção. O núcleo valida o valor e a permissão. */
export function useOpcoes({ estado, atualizar }: Pick<PropsConfig, 'estado' | 'atualizar'>) {
  const { executar } = useAcao()
  return {
    valor: (k: string) => estado.configuracoes[k] ?? '',
    definir: (chave: string) => (valor: string) =>
      void executar(chave, async () => {
        await api('salvar_configuracao', { chave, valor })
        await atualizar()
      }),
  }
}
