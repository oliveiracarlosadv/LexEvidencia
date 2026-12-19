import claro from '../recursos/logo-claro.svg'
import escuro from '../recursos/logo-escuro.svg'

export function Marca() {
  return (
    <div className="marca">
      <img className="so-claro" src={claro} alt="Lex Evidencia" />
      <img className="so-escuro" src={escuro} alt="Lex Evidencia" />
    </div>
  )
}
