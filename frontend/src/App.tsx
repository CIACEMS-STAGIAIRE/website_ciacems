import { BrowserRouter, Routes, Route } from 'react-router-dom'
import '@/assets/styles/App.css'
import { Navbar } from './components/Navbar'
import { Accueil } from './views/Accueil';

function App() {
  return (
    <BrowserRouter>
      <div className=' container bg-[#111318] min-h-[100vh]'>
        <div className='Header-Section rounded-[12px] '>
          <Navbar variant="mobile" />
          <Navbar variant="desktop1" />
        </div>

        <main>
          <Routes>
            <Route path="/" element={Accueil()} />
            <Route path="/services" element={<div>Services</div>} />
            <Route path="/realisations" element={<div>Réalisations</div>} />
            <Route path="/tarifs" element={<div>Tarifs</div>} />
            <Route path="/formations" element={<div>Formations</div>} />
            <Route path="/contact" element={<div>Nous contacter</div>} />
          </Routes>
        </main>
      </div>
    </BrowserRouter >
  )
}

export default App
