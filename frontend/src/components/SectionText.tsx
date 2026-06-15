import './SectionText.css';

interface SectionTextProps {
  variant?: 'mobile' | 'desktop';
}

export function SectionText({ variant = 'mobile' }: SectionTextProps) {
  const textSize = variant === 'mobile' ? '1.5rem' : '2rem';
  const descSize = variant === 'mobile' ? '15px' : '17px';
  const btnSize = variant === 'mobile' ? '15px' : '17px';

  return (
    <div className='st-mn'>
      <div className='st-ct'>
        <span className={`st-sp-1 text-[white] text-[${textSize}] font-semibold`}>Nous ne vendons </span>
        <span className={`st-sp-2 text-[#4A8EC4] text-[${textSize}] font-semibold`}> pas du code.</span>
        <span className={`st-sp-3 text-[#E8A820] text-[${textSize}] font-semibold`}>Nous pensons vos systèmes.</span>
      </div>

      <div className={`st-bt text-[${descSize}] text-[#ccc]`}>
        <p className='st-bt-p'>CIACEMS est <b className='st-bt-bd'>un cabinet d'ingénierie avancée</b> ancré dans les réalités africaines.
          Nous concevons, architecturons et sécurisons des environnements numériques qui
          répondent à <b className='st-bt-bd'>de vrais problèmes</b> — pas à des solutions importées.
        </p>
      </div>

      <div className='st-bt-cn'>
        <button className={`st-bt bg-[#E8A820] text-black rounded-[8px] text-[${btnSize}]`}>
          EXPLOREZ NOS OFFRES
        </button>
      </div>
    </div>
  );
}
