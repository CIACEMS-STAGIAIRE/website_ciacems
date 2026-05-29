import { SectionText } from './SectionText';
import { Stats } from './Stats';
import './HeroSection.css';

export function HeroSection() {
  return (
    <>
      {/* Mobile hero section */}
      <div className="hero-section">
        <div className="presentation-section">
          <SectionText variant="mobile" />
        </div>
        <Stats />
      </div>

      {/* Desktop hero section */}
      <div className="desktop-section">
        <svg width="0" height="0" style={{ position: 'absolute' }}>
          <defs>
            <clipPath id="shape-0" clipPathUnits="objectBoundingBox">
              <path d="M 0 0.0172 L 0 0.7685 Q 0 0.7857 0.0172 0.7857 L 0.7241 0.7857 Q 0.8236 0.7857 0.8274 0.9838 Q 0.8276 1 0.8359 1 L 0.9828 1 Q 1 1 1 0.9828 L 1 0.0172 Q 1 0 0.9828 0 L 0.9483 0 Q 0.931 0 0.931 0.0172 L 0.931 0.1256 Q 0.931 0.1429 0.9138 0.1429 L 0.0862 0.1429 Q 0.069 0.1429 0.069 0.1256 L 0.069 0.0172 Q 0.069 0 0.0517 0 L 0.0172 0 Q 0 0 0 0.0172 Z" />
            </clipPath>
            <clipPath id="shape-2" clipPathUnits="objectBoundingBox">
              <path d="M 1 1 L 0.021 1 Q 0 1 0 0.979 L 0 0.021 Q 0 0 0.021 0 L 0.8824 0 Q 1 0 1 1 Z" />
            </clipPath>
          </defs>
        </svg>

        <div style={{ position: 'relative', width: '100%', aspectRatio: '1450/700' }}>
          <div className='shape-0'>
            <div className='header-top'>
              <div className='NavbarBrand'>
                <span>CIA</span>
                <span>C</span>
                <span>EMS</span>
              </div>

              <div className='btnContact'>
                <span>NOUS CONTACTER</span>
              </div>
            </div>

            <SectionText variant="desktop" />
          </div>
          <div className='shape-2'>
            <Stats />
          </div>
        </div>
      </div>
    </>
  );
}
