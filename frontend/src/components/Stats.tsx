import './Stats.css';

const statsData = [
  { num: '3+', label: 'Applications en production' },
  { num: '100%', label: 'Stack moderne & souverain' },
  { num: '0', label: 'Compromis éthique accepté' },
  { num: '∞', label: 'Ambition africaine' }
];

export function Stats() {
  return (
    <div className="sa-mn">
      <div className="sa-rw">
        {statsData.map((stat, index) => (
          <div key={index} className="sa-it">
            <div className="sa-nm">{stat.num}</div>
            <div className="sa-lb">{stat.label}</div>
          </div>
        ))}
      </div>
    </div>
  );
}
