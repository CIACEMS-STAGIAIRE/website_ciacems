import { Link } from 'react-router-dom'
import './Footer.css';

const footerLinks = [
  { path: '/', label: 'Accueil' },
  { path: '/services', label: 'Services' },
  { path: '/realisations', label: 'Réalisations' },
  { path: '/tarifs', label: 'Tarifs' },
  { path: '/formations', label: 'Formations' },
  { path: '/contact', label: 'Nous contacter' }
];

const contactInfo = {
  email: 'contact@ciacems.com',
  phone: '+225 07 00 00 00 00',
  address: 'Abidjan, Côte d\'Ivoire'
};

export function Footer({ variant = 'mobile' }: { variant?: 'mobile' | 'desktop' | 'desktop1' }) {
  if (variant === 'mobile') {
    return (
      <div className='ft-mob'>
        <div className='ft-mob-ct'>
          <div className='ft-mob-br'>
            <FooterBrand />
          </div>

          <div className='ft-mob-sc'>
            <h3 className='ft-mob-sc-tt'>Navigation</h3>
            <ul className='ft-mob-sc-lk'>
              {footerLinks.map(link => (
                <li key={link.path} className='ft-mob-sc-lk-it'>
                  <Link to={link.path}>{link.label}</Link>
                </li>
              ))}
            </ul>
          </div>

          <div className='ft-mob-sc'>
            <h3 className='ft-mob-sc-tt'>Contact</h3>
            <ul className='ft-mob-sc-ct'>
              <li className='ft-mob-sc-ct-it'>{contactInfo.email}</li>
              <li className='ft-mob-sc-ct-it'>{contactInfo.phone}</li>
              <li className='ft-mob-sc-ct-it'>{contactInfo.address}</li>
            </ul>
          </div>
        </div>

        <div className='ft-mob-bt'>
          <p className='ft-mob-bt-tx'>&copy; {new Date().getFullYear()} CIACEMS. Tous droits réservés.</p>
        </div>
      </div>
    );
  }

  if (variant === 'desktop') {
    return (
      <div className='ft-dsk'>
        <div className='ft-dsk-ct'>
          <div className='ft-dsk-br'>
            <FooterBrand />
          </div>

          <div className='ft-dsk-sc-c'>
            <div className='ft-dsk-sc'>
              <h3 className='ft-dsk-sc-tt'>Navigation</h3>
              <ul className='ft-dsk-sc-lk'>
                {footerLinks.map(link => (
                  <li key={link.path} className='ft-dsk-sc-lk-it'>
                    <Link to={link.path}>{link.label}</Link>
                  </li>
                ))}
              </ul>
            </div>

            <div className='ft-dsk-sc'>
              <h3 className='ft-dsk-sc-tt'>Contact</h3>
              <ul className='ft-dsk-sc-ct'>
                <li className='ft-dsk-sc-ct-it'>{contactInfo.email}</li>
                <li className='ft-dsk-sc-ct-it'>{contactInfo.phone}</li>
                <li className='ft-dsk-sc-ct-it'>{contactInfo.address}</li>
              </ul>
            </div>
          </div>
        </div>

        <div className='ft-dsk-bt'>
          <p className='ft-dsk-bt-tx'>&copy; {new Date().getFullYear()} CIACEMS. Tous droits réservés.</p>
        </div>
      </div>
    );
  }

  if (variant === 'desktop1') {
    return (
      <div className='ft-dsk1'>
        <div className='ft-dsk1-ct'>
          <div className='ft-dsk1-br'>
            <FooterBrand />
          </div>

          <div className='ft-dsk1-sc-c'>
            <div className='ft-dsk1-sc'>
              <h3 className='ft-dsk1-sc-tt'>Navigation</h3>
              <ul className='ft-dsk1-sc-lk'>
                {footerLinks.map(link => (
                  <li key={link.path} className='ft-dsk1-sc-lk-it'>
                    <Link to={link.path}>{link.label}</Link>
                  </li>
                ))}
              </ul>
            </div>

            <div className='ft-dsk1-sc'>
              <h3 className='ft-dsk1-sc-tt'>Contact</h3>
              <ul className='ft-dsk1-sc-ct'>
                <li className='ft-dsk1-sc-ct-it'>{contactInfo.email}</li>
                <li className='ft-dsk1-sc-ct-it'>{contactInfo.phone}</li>
                <li className='ft-dsk1-sc-ct-it'>{contactInfo.address}</li>
              </ul>
            </div>
          </div>
        </div>

        <div className='ft-dsk1-bt'>
          <p className='ft-dsk1-bt-tx'>&copy; {new Date().getFullYear()} CIACEMS. Tous droits réservés.</p>
        </div>
      </div>
    );
  }

  return null;
}

export function FooterBrand() {
  return (
    <div className='ft-br'>
      <span className='ft-br-sp-1'>CIA</span>
      <span className='ft-br-sp-2'>C</span>
      <span className='ft-br-sp-3'>EMS</span>
    </div>
  );
}
