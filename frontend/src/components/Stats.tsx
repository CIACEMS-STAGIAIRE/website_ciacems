import './Stats.css';

const statsData = [
  { num: '3+', label: 'Applications en production' },
  { num: '100%', label: 'Stack moderne & souverain' },
  { num: '0', label: 'Compromis éthique accepté' },
  { num: '∞', label: 'Ambition africaine' }
];

export function Stats() {
  return (
    <div className="Stat-section">
      <div className="stat-row">
        {statsData.map((stat, index) => (
          <div key={index} className="stat">
            <div className="num">{stat.num}</div>
            <div className="label">{stat.label}</div>
          </div>
        ))}
      </div>
    </div>
  );
}
