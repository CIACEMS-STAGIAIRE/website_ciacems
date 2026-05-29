import { useState } from 'react'
import { Link } from 'react-router-dom'
import CloseToMenuTransitionIcon from '@iconify-react/line-md/close-to-menu-transition';
import MenuToCloseTransitionIcon from '@iconify-react/line-md/menu-to-close-transition';
import './Navbar.css';

const navLinks = [
  { path: '/', label: 'Accueil' },
  { path: '/services', label: 'Services' },
  { path: '/realisations', label: 'Réalisations' },
  { path: '/tarifs', label: 'Tarifs' },
  { path: '/formations', label: 'Formations', isFormation: true },
  { path: '/contact', label: 'Nous contacter', isButton: true }
];

export function Navbar({ variant = 'mobile' }: { variant?: 'mobile' | 'desktop' | 'desktop1' }) {
  const [isOpen, setIsOpen] = useState(false);

  if (variant === 'mobile') {
    return (
      <div className='NavBar flex bg-[#0C0C0D] rounded-[12px] justify-between items-center'>
        <NavbarBrand />
        <div className='Mobile-NavbarToggle'>
          {!isOpen ? (
            <CloseToMenuTransitionIcon height="1em" className='Mobile-NavbarToggleIcon' onClick={() => setIsOpen(true)} />
          ) : (
            <MenuToCloseTransitionIcon height="1em" className='Mobile-NavbarToggleIcon' onClick={() => setIsOpen(false)} />
          )}
          <div className={`NavBar-items ${isOpen ? 'open' : ''}`}>
            <ul className='NavItems'>
              {navLinks.map(link => (
                <li key={link.path} className={link.isFormation ? 'border-b-[1px] border-[#fff] itemFormation' : link.isButton ? 'BtnContact' : ''}>
                  <Link to={link.path}>{link.label}</Link>
                </li>
              ))}
            </ul>
          </div>
        </div>
      </div>
    );
  }

  if (variant === 'desktop1') {
    return (
      <div className='Navbar-desktop1'>
        <svg width="0" height="0" style={{ position: 'absolute' }}>
          <defs>
            <clipPath id="shape-1" clipPathUnits="objectBoundingBox">
              <path d="M 0.0203 0 L 0.9797 0 Q 1 0 1 0.0203 L 1 0.9797 Q 1 1 0.9797 1 L 0.0203 1 Q 0 1 0 0.9797 L 0 0.0203 Q 0 0 0.0203 0 Z" />
            </clipPath>
          </defs>
        </svg>
        <div style={{ position: 'relative', width: '100%', aspectRatio: '1450/700' }}>
          <div className='shape-1'>
            <NavbarBrand />
            <div className="NavBar-items">
              <ul className='NavItems'>
                {navLinks.filter(link => !link.isButton).map(link => (
                  <li key={link.path} className={link.isFormation ? 'itemFormation' : ''}>
                    <Link to={link.path}>{link.label}</Link>
                  </li>
                ))}
              </ul>
            </div>
            <div className='btnContact'>
              <Link to="/contact"><span>NOUS CONTACTER</span></Link>
            </div>
          </div>
        </div>
      </div>
    );
  }

  return null;
}

function NavbarBrand() {
  return (
    <div className='NavbarBrand'>
      <span>CIA</span>
      <span>C</span>
      <span>EMS</span>
    </div>
  );
}
