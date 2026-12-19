import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { App } from './App'
import { ProvedorAmbiente } from './componentes/base'
import './estilos/app.css'

createRoot(document.getElementById('raiz')!).render(
  <StrictMode>
    <ProvedorAmbiente>
      <App />
    </ProvedorAmbiente>
  </StrictMode>,
)
