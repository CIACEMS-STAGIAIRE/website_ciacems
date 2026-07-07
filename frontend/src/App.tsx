import { BrowserRouter, Routes, Route } from 'react-router-dom'
import '@/assets/styles/App.css'
import '@/assets/styles/cursor.css'
import { Navbar } from './components/Navbar'
import { Footer } from './components/Footer'
import { CustomCursor } from './components/CustomCursor'
import { Accueil } from './views/public/Accueil';
import {Services} from './views/public/services'
import {Realisation} from './views/public/realisation'
import {Tarifs} from './views/public/tarifs'
import {Formations} from './views/public/formations'
import { AdminLogin } from './views/admin/AdminLogin'
import { AdminDashboard } from './views/admin/AdminDashboard'

function App() {
  return (
    <BrowserRouter>
      <Routes>
        {/* Routes principales avec Navbar et Footer */}
        <Route path="/" element={
          <div className='ap-cn custom-cursor-active container bg-[#111318] min-h-[100vh]'>
            <CustomCursor />
            <div className='ap-hd-sc Header-Section rounded-[12px] '>
              <Navbar variant="mobile" />
              <Navbar variant="desktop" />
              <Navbar variant="desktop1" />
            </div>
            <main className="ap-mn">
              <Accueil />
            </main>
            <div className='ap-ft-sc'>
              <Footer variant="mobile" />
              <Footer variant="desktop" />
              <Footer variant="desktop1" />
            </div>
          </div>
        } />
        <Route path="/services" element={
          <div className='ap-cn custom-cursor-active container bg-[#111318] min-h-[100vh]'>
            <CustomCursor />
            <div className='ap-hd-sc Header-Section rounded-[12px] '>
              <Navbar variant="mobile" />
              <Navbar variant="desktop" />
              <Navbar variant="desktop1" />
            </div>
            <main className="ap-mn">
              <Services />
            </main>
            <div className='ap-ft-sc'>
              <Footer variant="mobile" />
              <Footer variant="desktop" />
              <Footer variant="desktop1" />
            </div>
          </div>
        } />
        <Route path="/realisations" element={
          <div className='ap-cn custom-cursor-active container bg-[#111318] min-h-[100vh]'>
            <CustomCursor />
            <div className='ap-hd-sc Header-Section rounded-[12px] '>
              <Navbar variant="mobile" />
              <Navbar variant="desktop" />
              <Navbar variant="desktop1" />
            </div>
            <main className="ap-mn">
              <Realisation />
            </main>
            <div className='ap-ft-sc'>
              <Footer variant="mobile" />
              <Footer variant="desktop" />
              <Footer variant="desktop1" />
            </div>
          </div>
        } />
        <Route path="/tarifs" element={
          <div className='ap-cn custom-cursor-active container bg-[#111318] min-h-[100vh]'>
            <CustomCursor />
            <div className='ap-hd-sc Header-Section rounded-[12px] '>
              <Navbar variant="mobile" />
              <Navbar variant="desktop" />
              <Navbar variant="desktop1" />
            </div>
            <main className="ap-mn">
              <Tarifs />
            </main>
            <div className='ap-ft-sc'>
              <Footer variant="mobile" />
              <Footer variant="desktop" />
              <Footer variant="desktop1" />
            </div>
          </div>
        } />
        <Route path="/formations" element={
          <div className='ap-cn custom-cursor-active container bg-[#111318] min-h-[100vh]'>
            <CustomCursor />
            <div className='ap-hd-sc Header-Section rounded-[12px] '>
              <Navbar variant="mobile" />
              <Navbar variant="desktop" />
              <Navbar variant="desktop1" />
            </div>
            <main className="ap-mn">
              <Formations />
            </main>
            <div className='ap-ft-sc'>
              <Footer variant="mobile" />
              <Footer variant="desktop" />
              <Footer variant="desktop1" />
            </div>
          </div>
        } />
        <Route path="/contact" element={
          <div className='ap-cn custom-cursor-active container bg-[#111318] min-h-[100vh]'>
            <CustomCursor />
            <div className='ap-hd-sc Header-Section rounded-[12px] '>
              <Navbar variant="mobile" />
              <Navbar variant="desktop" />
              <Navbar variant="desktop1" />
            </div>
            <main className="ap-mn">
              <div className="ap-ct-ph">Nous contacter</div>
            </main>
            <div className='ap-ft-sc'>
              <Footer variant="mobile" />
              <Footer variant="desktop" />
              <Footer variant="desktop1" />
            </div>
          </div>
        } />
        
        {/* Routes admin séparées sans Navbar et Footer */}
        <Route path="/admin/login" element={<AdminLogin />} />
        <Route path="/admin/dashboard" element={<AdminDashboard />} />
      </Routes>
    </BrowserRouter >
  )
}

export default App
