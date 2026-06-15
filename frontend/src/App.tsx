import { BrowserRouter, Routes, Route } from 'react-router-dom'
import '@/assets/styles/App.css'
import '@/assets/styles/cursor.css'
import { Navbar } from './components/Navbar'
import { Footer } from './components/Footer'
import { CustomCursor } from './components/CustomCursor'
import { Accueil } from './views/Accueil';
import {Services} from './views/services'
import {Realisation} from './views/realisation'
import {Tarifs} from './views/tarifs'
import {Formations} from './views/formations'

function App() {
  return (
    <BrowserRouter>
      <div className='ap-cn container bg-[#111318] min-h-[100vh]'>
        <CustomCursor />
        <div className='ap-hd-sc Header-Section rounded-[12px] '>
          <Navbar variant="mobile" />
          <Navbar variant="desktop" />
          <Navbar variant="desktop1" />
        </div>

        <main className="ap-mn">
          <Routes>
            <Route path="/" element={<Accueil />} />
            <Route path="/services" element={<Services />} />
            <Route path="/realisations" element={<Realisation />} />
            <Route path="/tarifs" element={<Tarifs />} />
            <Route path="/formations" element={<Formations />} />
            <Route path="/contact" element={<div className="ap-ct-ph">Nous contacter</div>} />
          </Routes>
        </main>
        
        <div className='ap-ft-sc'>
          <Footer variant="mobile" />
          <Footer variant="desktop" />
          <Footer variant="desktop1" />
        </div>
      </div>
    </BrowserRouter >
  )
}

export default App
