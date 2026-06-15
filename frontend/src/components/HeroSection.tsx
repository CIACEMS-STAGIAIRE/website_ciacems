import { SectionText } from './SectionText';
import { Stats } from './Stats';
import './HeroSection.css';
import { NavbarBrand } from './Navbar';
import { Link } from 'react-router-dom';
import { useState, useEffect } from 'react';

export function HeroSection() {
  const [screenSize, setScreenSize] = useState<'mobile' | 'desktop-medium' | 'desktop-large'>('mobile');

  useEffect(() => {
    const handleResize = () => {
      const width = window.innerWidth;
      if (width <= 900) {
        setScreenSize('mobile');
      } else if (width <= 1265) {
        setScreenSize('desktop-medium');
      } else {
        setScreenSize('desktop-large');
      }
    };

    handleResize();
    window.addEventListener('resize', handleResize);
    return () => window.removeEventListener('resize', handleResize);
  }, []);

  const renderMobileSection = () => (
    <div className="hs-mob">
      <div className="hs-mob-pr">
        <SectionText variant="mobile" />
      </div>
      <div className="hs-mob-st">
        <Stats />
      </div>
    </div>
  );

  const renderDesktopMediumSection = () => (
    <div className="hs-dsk-md">
      <svg className="hs-dsk-md-sv" width="0" height="0" style={{ position: 'absolute' }}>
        <defs>
          <clipPath id="shape-0" clipPathUnits="objectBoundingBox">
            <path d="M 0 0.0172 L 0 0.7685 Q 0 0.7857 0.0172 0.7857 L 0.7241 0.7857 Q 0.8236 0.7857 0.8274 0.9838 Q 0.8276 1 0.8359 1 L 0.9828 1 Q 1 1 1 0.9828 L 1 0.0172 Q 1 0 0.9828 0 L 0.9483 0 Q 0.931 0 0.931 0.0172 L 0.931 0.1256 Q 0.931 0.1429 0.9138 0.1429 L 0.0862 0.1429 Q 0.069 0.1429 0.069 0.1256 L 0.069 0.0172 Q 0.069 0 0.0517 0 L 0.0172 0 Q 0 0 0 0.0172 Z" />
          </clipPath>
          <clipPath id="shape-2" clipPathUnits="objectBoundingBox">
            <path d="M 1 1 L 0.021 1 Q 0 1 0 0.979 L 0 0.021 Q 0 0 0.021 0 L 0.8824 0 Q 1 0 1 1 Z" />
          </clipPath>
        </defs>
      </svg>

      <div className="hs-dsk-md-cn" style={{ position: 'relative', width: '100%', aspectRatio: '1450/700' }}>
        <div className='hs-dsk-md-sh0'>
          <SectionText variant="desktop" />
        </div>
        <div className='hs-dsk-md-sh2'>
          <Stats />
        </div>
      </div>
    </div>
  );

  const renderDesktopLargeSection = () => (
    <div className='hs-dsk-lg Normal-desktop'>
      <svg className="hs-dsk-lg-sv" width="0" height="0" style={{ position: 'absolute' }}>
        <defs>
          <clipPath id="shape-4" clipPathUnits="objectBoundingBox">
            <path d="M 0 0.0172 L 0 0.7685 Q 0 0.7857 0.0172 0.7857 L 0.7241 0.7857 Q 0.8236 0.7857 0.8274 0.9838 Q 0.8276 1 0.8359 1 L 0.9828 1 Q 1 1 1 0.9828 L 1 0.0172 Q 1 0 0.9828 0 L 0.8345 0 Q 0.8276 0 0.8274 0.0135 Q 0.8243 0.1429 0.7586 0.1429 L 0.2414 0.1429 Q 0.1757 0.1429 0.1726 0.0135 Q 0.1724 0 0.1655 0 L 0.0172 0 Q 0 0 0 0.0172 Z" />
          </clipPath>
          <clipPath id="shape-5" clipPathUnits="objectBoundingBox">
            <path d="M 1 1 L 0.021 1 Q 0 1 0 0.979 L 0 0.021 Q 0 0 0.021 0 L 0.8824 0 Q 1 0 1 1 Z" />
          </clipPath>
        </defs>
      </svg>

      <div className="hs-dsk-lg-cn" style={{ position: 'relative', width: '100%', aspectRatio: '1450/700' }}>
        <div className='hs-dsk-lg-sh4'>
          <div className='hs-dsk-lg-hd global-header'>
              <NavbarBrand />

            <div className='hs-dsk-lg-bt btnContact'>
              <Link to="/contact"><span className="hs-dsk-lg-bt-sp">NOUS CONTACTER</span></Link>
            </div>
          </div>

          <div className="hs-dsk-lg-ct">
            <SectionText variant="desktop" />
          </div>
        </div>
        <div className='hs-dsk-lg-sh5'>
          <Stats />
        </div>
      </div>
    </div>
  );

  return (
    <>
      {screenSize === 'mobile' && renderMobileSection()}
      {screenSize === 'desktop-medium' && renderDesktopMediumSection()}
      {screenSize === 'desktop-large' && renderDesktopLargeSection()}
    </>
  );
}
