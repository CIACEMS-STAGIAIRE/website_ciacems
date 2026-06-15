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
      <div className='nv-mob flex bg-[#0C0C0D] rounded-[12px] justify-between items-center'>
        <NavbarBrand />
        <div className='nv-mob-tg'>
          {!isOpen ? (
            <CloseToMenuTransitionIcon height="1em" className='nv-mob-tg-ic' onClick={() => setIsOpen(true)} />
          ) : (
            <MenuToCloseTransitionIcon height="1em" className='nv-mob-tg-ic' onClick={() => setIsOpen(false)} />
          )}
          <div className={`nv-mob-it ${isOpen ? 'open' : ''}`}>
            <ul className='nv-mob-it-ls'>
              {navLinks.map(link => (
                <li key={link.path} className={`nv-mob-it-ls-it ${link.isFormation ? 'border-b-[1px] border-[#fff] nv-it-fm' : link.isButton ? 'btnContact' : ''}`}>
                  <Link to={link.path}>{link.label}</Link>
                </li>
              ))}
            </ul>
          </div>
        </div>
      </div>
    );
  }

  if (variant === 'desktop') {
    return (
      <div className='nv-dsk'>
        <svg className="nv-dsk-sv" width="0" height="0" style={{ position: 'absolute' }}>
          <defs>
            <clipPath id="shape-3" clipPathUnits="objectBoundingBox">
              <path d="M 0 0 L 1 0 Q 1 1 0.9032 1 L 0.0968 1 Q 0 1 0 0 Z" />
            </clipPath>
          </defs>
        </svg>

        <div className="nv-dsk-cn" style={{ position: 'relative', width: '100%', aspectRatio: '1450/700' }}>
          <div className='nv-dsk-sh'>
            <div className="nv-dsk-it">
              <ul className='nv-dsk-it-ls'>
                {navLinks.filter(link => !link.isButton).map(link => (
                  <li key={link.path} className={`nv-dsk-it-ls-it ${link.isFormation ? 'nv-it-fm' : ''}`}>
                    <Link to={link.path}>{link.label}</Link>
                  </li>
                ))}
              </ul>
            </div>
          </div>
        </div>
      </div>
    );
  }

  if (variant === 'desktop1') {
    return (
      <div className='nv-dsk1'>
        <svg className="nv-dsk1-sv" width="0" height="0" style={{ position: 'absolute' }}>
          <defs>
            <clipPath id="shape-1" clipPathUnits="objectBoundingBox">
              <path d="M 0.0203 0 L 0.9797 0 Q 1 0 1 0.0203 L 1 0.9797 Q 1 1 0.9797 1 L 0.0203 1 Q 0 1 0 0.9797 L 0 0.0203 Q 0 0 0.0203 0 Z" />
            </clipPath>
          </defs>
        </svg>
        <div className="nv-dsk1-cn" style={{ position: 'relative', width: '100%', aspectRatio: '1450/700' }}>
          <div className='nv-dsk1-sh'>
            <NavbarBrand />
            <div className="nv-dsk1-it">
              <ul className='nv-dsk1-it-ls'>
                {navLinks.filter(link => !link.isButton).map(link => (
                  <li key={link.path} className={`nv-dsk1-it-ls-it ${link.isFormation ? 'nv-it-fm' : ''}`}>
                    <Link to={link.path}>{link.label}</Link>
                  </li>
                ))}
              </ul>
            </div>
            <div className='nv-dsk1-bt btnContact'>
              <Link to="/contact"><span className="nv-dsk1-bt-sp">NOUS CONTACTER</span></Link>
            </div>
          </div>
        </div>
      </div>
    );
  }

  return null;
}

export function NavbarBrand() {
  return (
    <div className='nv-br'>
      <span className='nv-br-sp-1'>CIA</span>
      <span className='nv-br-sp-2'>C</span>
      <span className='nv-br-sp-3'>EMS</span>
    </div>
  );
}
