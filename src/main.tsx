import '@fontsource-variable/cinzel/wght.css'
import '@fontsource-variable/instrument-sans/wght.css'
import './styles.css'
import './account.css'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { App } from './app'
import { fail, start } from './store'

start().catch(fail)
createRoot(document.getElementById('root')!).render(<StrictMode><App /></StrictMode>)
