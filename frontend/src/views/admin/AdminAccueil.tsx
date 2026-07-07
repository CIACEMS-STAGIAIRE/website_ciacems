import { useState, useEffect } from 'react';
import { Icon } from '@iconify-icon/react';
import '@/assets/styles/admin/admin-base.css';
import '@/assets/styles/admin/AdminAccueil.css';
import { api } from '@/api';

interface Stat {
  id: number;
  label: string;
  value: string;
  icon: string;
  color: 'green' | 'blue' | 'orange' | 'red';
}

interface AdminAccueilProps {
  data: any;
  onSave: (data: any) => void;
}

export function AdminAccueil({ data, onSave }: AdminAccueilProps) {
  const [localData, setLocalData] = useState(data.accueil || {});
  
  const [stats, setStats] = useState<Stat[]>([]);

  const [editingStats, setEditingStats] = useState(false);
  const [tempStats, setTempStats] = useState<Stat[]>([]);
  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    const fetchData = async () => {
      try {
        const dbStats = await api.statistiques.getAll();
        const mappedStats = dbStats
          .filter((s: any) => s.page === 'ACCUEIL')
          .map((s: any) => ({ id: s.id, label: s.nom, value: s.chiffre, icon: 'mdi:chart-line', color: 'blue' }));
        setStats(mappedStats);
      } catch (err) {
        console.error(err);
      } finally {
        setIsLoading(false);
      }
    };
    fetchData();
  }, []);

  const handleSaveContact = () => {
    const newData = {
      ...data,
      accueil: {
        ...localData,
        localisation: (document.getElementById('accueil_localisation') as HTMLInputElement)?.value || '',
        email: (document.getElementById('accueil_email') as HTMLInputElement)?.value || '',
        intervention: (document.getElementById('accueil_intervention') as HTMLInputElement)?.value || ''
      }
    };
    onSave(newData);
    setLocalData(newData.accueil);
  };

  const handleSaveMission = () => {
    const newData = {
      ...data,
      accueil: {
        ...localData,
        mission: {
          title: (document.getElementById('accueil_mission_title') as HTMLInputElement)?.value || '',
          description: (document.getElementById('accueil_mission_desc') as HTMLTextAreaElement)?.value || '',
          cta: (document.getElementById('accueil_mission_cta') as HTMLInputElement)?.value || ''
        }
      }
    };
    onSave(newData);
    setLocalData(newData.accueil);
  };

  const handleSaveStats = async () => {
    const deleted = stats.filter(s => !tempStats.some(t => t.id === s.id));
    for (const d of deleted) if (d.id < 1000000000000) await api.statistiques.delete(d.id);
    
    for (const t of tempStats) {
      if (t.id > 1000000000000) {
        await api.statistiques.create({ nom: t.label, chiffre: t.value, page: 'ACCUEIL', ordre: 1 });
      } else {
        await api.statistiques.update(t.id, { nom: t.label, chiffre: t.value });
      }
    }
    const refreshed = await api.statistiques.getAll();
    setStats(refreshed.filter((s: any) => s.page === 'ACCUEIL').map((s: any) => ({ id: s.id, label: s.nom, value: s.chiffre, icon: 'mdi:chart-line', color: 'blue' })));
    setEditingStats(false);
  };

  const handleStatChange = (index: number, field: keyof Stat, value: string) => {
    const newStats = [...tempStats];
    newStats[index] = { ...newStats[index], [field]: value };
    setTempStats(newStats);
  };

  const handleAddStat = () => {
    const newStat: Stat = {
      id: Date.now(),
      label: 'Nouvelle statistique',
      value: '0',
      icon: 'mdi:chart-line',
      color: 'green'
    };
    setTempStats([...tempStats, newStat]);
  };

  const handleRemoveStat = (id: number) => {
    setTempStats(tempStats.filter((stat: Stat) => stat.id !== id));
  };

  if (isLoading) return <div className="page-enter">Chargement...</div>;

  return (
    <div className="page-enter admin-accueil">
      <div className="section-label" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
          <Icon icon="mdi:chart-bar" style={{ fontSize: '16px', color: 'var(--accent)' }} />
          Statistiques
        </div>
        {!editingStats ? (
          <button className="btn-secondary btn-sm" onClick={() => { setTempStats(stats); setEditingStats(true); }}>
            <Icon icon="mdi:pencil-outline" style={{ marginRight: '4px' }} />
            Modifier
          </button>
        ) : (
          <div style={{ display: 'flex', gap: '8px' }}>
            <button className="btn-secondary btn-sm" onClick={() => { setEditingStats(false); setTempStats(stats); }}>
              <Icon icon="mdi:close" style={{ marginRight: '4px' }} />
              Annuler
            </button>
            <button className="btn-primary btn-sm" onClick={handleSaveStats}>
              <Icon icon="mdi:check" style={{ marginRight: '4px' }} />
              Sauvegarder
            </button>
          </div>
        )}
      </div>

      {editingStats ? (
        <div className="card" style={{ marginBottom: '28px' }}>
          {tempStats.map((stat: Stat, index: number) => (
            <div key={stat.id} style={{ display: 'grid', gridTemplateColumns: '1fr 1fr 1fr 1fr auto', gap: '12px', marginBottom: '16px', paddingBottom: '16px', borderBottom: index < tempStats.length - 1 ? '1px solid var(--border)' : 'none' }}>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Label</label>
                <input 
                  type="text" 
                  value={stat.label}
                  onChange={(e) => handleStatChange(index, 'label', e.target.value)}
                />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Valeur</label>
                <input 
                  type="text" 
                  value={stat.value}
                  onChange={(e) => handleStatChange(index, 'value', e.target.value)}
                />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Icône</label>
                <input 
                  type="text" 
                  value={stat.icon}
                  onChange={(e) => handleStatChange(index, 'icon', e.target.value)}
                />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Couleur</label>
                <select 
                  value={stat.color}
                  onChange={(e) => handleStatChange(index, 'color', e.target.value as 'green' | 'blue' | 'orange' | 'red')}
                >
                  <option value="green">Vert</option>
                  <option value="blue">Bleu</option>
                  <option value="orange">Orange</option>
                  <option value="red">Rouge</option>
                </select>
              </div>
              <button className="btn-danger btn-sm" onClick={() => handleRemoveStat(stat.id)} style={{ height: '42px', alignSelf: 'flex-end' }}>
                <Icon icon="mdi:trash-can-outline" />
              </button>
            </div>
          ))}
          <button className="btn-secondary" onClick={handleAddStat} style={{ marginTop: '16px' }}>
            <Icon icon="mdi:plus" style={{ marginRight: '6px' }} />
            Ajouter une statistique
          </button>
        </div>
      ) : (
        <div className="stat-grid">
          {stats.length > 0 ? (
            stats.map((stat: Stat) => (
              <div key={stat.id} className={`stat-card ${stat.color}`}>
                <div className="stat-label">{stat.label}</div>
                <div className="stat-value">{stat.value}</div>
                <div className={`stat-icon ${stat.color}`}>
                  <Icon icon={stat.icon} style={{ fontSize: '20px' }} />
                </div>
              </div>
            ))
          ) : (
            <div style={{ gridColumn: '1 / -1', textAlign: 'center', padding: '2rem', color: 'var(--text-muted)' }}>Aucune donnée</div>
          )}
        </div>
      )}

      <div className="section-divider"></div>
      
      <div className="section-label" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
        <Icon icon="mdi:map-marker-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
        Informations de contact
      </div>
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(220px, 1fr))', gap: '16px', marginBottom: '28px' }}>
        <div className="input-group">
          <label>Localisation</label>
          <input 
            type="text" 
            id="accueil_localisation" 
            defaultValue={localData.localisation || ''} 
          />
        </div>
        <div className="input-group">
          <label>Email</label>
          <input 
            type="text" 
            id="accueil_email" 
            defaultValue={localData.email || ''} 
          />
        </div>
        <div className="input-group">
          <label>Zone d'intervention</label>
          <input 
            type="text" 
            id="accueil_intervention" 
            defaultValue={localData.intervention || ''} 
          />
        </div>
      </div>
      <button 
        className="btn-primary" 
        style={{ width: 'auto', padding: '10px 20px' }}
        onClick={handleSaveContact}
      >
        <Icon icon="mdi:content-save-outline" style={{ marginRight: '6px' }} />
        Sauvegarder le contact
      </button>

      <div className="section-divider"></div>
      
      <div className="section-label" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
        <Icon icon="mdi:bullhorn-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
        Section "Une mission commence par une conversation"
      </div>
      <div className="input-group">
        <label>Titre</label>
        <input 
          type="text" 
          id="accueil_mission_title" 
          defaultValue={localData.mission?.title || ''} 
        />
      </div>
      <div className="input-group">
        <label>Description</label>
        <textarea 
          id="accueil_mission_desc" 
          rows={3} 
          style={{ resize: 'vertical' }}
          defaultValue={localData.mission?.description || ''}
        ></textarea>
      </div>
      <div className="input-group">
        <label>Bouton CTA</label>
        <input 
          type="text" 
          id="accueil_mission_cta" 
          defaultValue={localData.mission?.cta || ''} 
        />
      </div>
      <button 
        className="btn-primary" 
        style={{ width: 'auto', padding: '10px 20px' }}
        onClick={handleSaveMission}
      >
        <Icon icon="mdi:content-save-outline" style={{ marginRight: '6px' }} />
        Sauvegarder la mission
      </button>
    </div>
  );
}
