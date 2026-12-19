import { Copy } from 'lucide-react'
import { useState } from 'react'
import { Botao, Marcar, useAmbiente } from '../../componentes/base'

export function CodigoRecuperacao({ codigo, continuar }: { codigo: string; continuar: () => void }) {
  const { avisar } = useAmbiente()
  const [guardado, setGuardado] = useState(false)
  return (
    <main className="acesso">
      <div className="cartao">
        <h1>Guarde o código de recuperação</h1>
        <p>Ele é a única forma de redefinir a senha sem perder os dados cifrados. O aplicativo não guarda uma cópia e não o mostra de novo.</p>
        <p className="codigo">{codigo}</p>
        <Botao icone={<Copy size={16} />} onClick={() => navigator.clipboard.writeText(codigo).then(() => avisar('Código copiado.'), () => avisar('Não foi possível copiar. Anote o código.', true))}>Copiar código</Botao>
        <Marcar marcado={guardado} aoMudar={setGuardado}>Guardei o código em local seguro</Marcar>
        <Botao variante="primario" disabled={!guardado} onClick={continuar}>Continuar</Botao>
      </div>
    </main>
  )
}
