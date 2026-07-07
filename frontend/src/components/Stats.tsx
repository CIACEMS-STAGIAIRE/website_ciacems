import { useState, useEffect } from 'react';
import { api } from '@/api';
import './Stats.css';



export function Stats() {
  const [statsData, setStatsData] = useState<any[]>([]);

  useEffect(() => {
    api.statistiques.getAll().then(dbStats => {
      const accueilStats = dbStats.filter((s: any) => s.page === 'ACCUEIL').map((s: any) => ({
        num: s.chiffre,
        label: s.nom
      }));
      if (accueilStats.length > 0) {
        setStatsData(accueilStats);
      }
    }).catch(console.error);
  }, []);

  return (
    <div className="sa-mn">
      <div className="sa-rw">
        {statsData.length > 0 ? (
          statsData.map((stat, index) => (
            <div key={index} className="sa-it">
              <div className="sa-nm">{stat.num}</div>
              <div className="sa-lb">{stat.label}</div>
            </div>
          ))
        ) : (
          <div style={{ textAlign: 'center', padding: '2rem', width: '100%', color: 'var(--text-muted)' }}>Aucune donnée</div>
        )}
      </div>
    </div>
  );
}
