import { useState, useEffect } from 'react';
import { Icon } from '@iconify-icon/react';
import '@/assets/styles/admin/admin-base.css';
import '@/assets/styles/admin/AdminFormation.css';
import { api } from '@/api';

interface Stat {
  id: number;
  label: string;
  value: string;
  icon: string;
  color: 'green' | 'blue' | 'orange' | 'red';
}

interface AdminFormationProps {
  data: any;
  onSave: (data: any) => void;
}

export function AdminFormation({ data, onSave }: AdminFormationProps) {
  const formationData = data.formation || {};
  
  const [stats, setStats] = useState<Stat[]>([]);
  const [catalogue, setCatalogue] = useState<any[]>([]);

  const [editingStats, setEditingStats] = useState(false);
  const [tempStats, setTempStats] = useState<Stat[]>([]);
  const [editingCatalogue, setEditingCatalogue] = useState(false);
  const [tempCatalogue, setTempCatalogue] = useState<any[]>([]);
  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    const fetchData = async () => {
      try {
        const [dbStats, dbFormations] = await Promise.all([
          api.statistiques.getAll(),
          api.formations.getAll(),
        ]);
        
        const mappedStats = dbStats
          .filter((s: any) => s.page === 'FORMATION')
          .map((s: any) => ({ id: s.id, label: s.nom, value: s.chiffre, icon: 'mdi:chart-line', color: 'blue' }));
        setStats(mappedStats);
        
        const mappedFormations = dbFormations.map((f: any) => {
          let meta = { niveau: '', duree: '', prix: '', places: '' };
          if (f.descriptionBref) {
            try { meta = JSON.parse(f.descriptionBref); } catch (e) {}
          }
          return { id: f.id, titre: f.nom, niveau: meta.niveau, duree: meta.duree, prix: meta.prix, places: meta.places };
        });
        setCatalogue(mappedFormations);
      } catch (err) {
        console.error(err);
      } finally {
        setIsLoading(false);
      }
    };
    fetchData();
  }, []);

  const handleSaveInfo = () => {
    const newData = {
      ...data,
      formation: {
        ...formationData,
        tauxReussite: (document.getElementById('form_tauxReussite') as HTMLInputElement)?.value || '',
        elevesMax: (document.getElementById('form_elevesMax') as HTMLInputElement)?.value || '',
        pratiqueProjets: (document.getElementById('form_pratique') as HTMLInputElement)?.value || '',
        certifications: (document.getElementById('form_certifications') as HTMLInputElement)?.value || ''
      }
    };
    onSave(newData);
  };

  const handleSaveStats = async () => {
    const deleted = stats.filter(s => !tempStats.some(t => t.id === s.id));
    for (const d of deleted) if (d.id < 1000000000000) await api.statistiques.delete(d.id);
    
    for (const t of tempStats) {
      if (t.id > 1000000000000) {
        await api.statistiques.create({ nom: t.label, chiffre: t.value, page: 'FORMATION', ordre: 1 });
      } else {
        await api.statistiques.update(t.id, { nom: t.label, chiffre: t.value });
      }
    }
    const refreshed = await api.statistiques.getAll();
    setStats(refreshed.filter((s: any) => s.page === 'FORMATION').map((s: any) => ({ id: s.id, label: s.nom, value: s.chiffre, icon: 'mdi:chart-line', color: 'blue' })));
    setEditingStats(false);
  };

  const handleSaveCatalogue = async () => {
    const deleted = catalogue.filter(c => !tempCatalogue.some(t => t.id === c.id));
    for (const d of deleted) if (d.id < 1000000000000) await api.formations.delete(d.id);
    
    for (const t of tempCatalogue) {
      const metaStr = JSON.stringify({ niveau: t.niveau, duree: t.duree, prix: t.prix, places: t.places });
      if (t.id > 1000000000000) {
        await api.formations.create({ nom: t.titre, description: 'Description', descriptionBref: metaStr });
      } else {
        await api.formations.update(t.id, { nom: t.titre, description: 'Description', descriptionBref: metaStr });
      }
    }
    const refreshed = await api.formations.getAll();
    setCatalogue(refreshed.map((f: any) => {
      let meta = { niveau: '', duree: '', prix: '', places: '' };
      if (f.descriptionBref) { try { meta = JSON.parse(f.descriptionBref); } catch (e) {} }
      return { id: f.id, titre: f.nom, niveau: meta.niveau, duree: meta.duree, prix: meta.prix, places: meta.places };
    }));
    setEditingCatalogue(false);
  };

  const handleStatChange = (index: number, field: keyof Stat, value: string) => {
    const newStats = [...tempStats];
    newStats[index] = { ...newStats[index], [field]: value };
    setTempStats(newStats);
  };

  const handleAddStat = () => {
    setTempStats([...tempStats, { id: Date.now(), label: 'Nouvelle statistique', value: '0', icon: 'mdi:chart-line', color: 'green' }]);
  };

  const handleRemoveStat = (id: number) => {
    setTempStats(tempStats.filter((stat: Stat) => stat.id !== id));
  };

  const handleAddFormation = () => {
    setTempCatalogue([...tempCatalogue, {
      id: Date.now(), titre: 'Nouvelle formation', niveau: 'Débutant', duree: '40h', prix: '0€', places: '10'
    }]);
  };

  const handleFormationChange = (index: number, field: string, value: string) => {
    const newCatalogue = [...tempCatalogue];
    newCatalogue[index] = { ...newCatalogue[index], [field]: value };
    setTempCatalogue(newCatalogue);
  };

  const handleRemoveFormation = (id: number) => {
    setTempCatalogue(tempCatalogue.filter((formation: any) => formation.id !== id));
  };

  const formateurs = formationData.formateurs || [];

  if (isLoading) return <div className="page-enter">Chargement...</div>;

  return (
    <div className="page-enter admin-formation">
      {/* Stats Section */}
      <div className="section-label" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
          <Icon icon="mdi:chart-bar" style={{ fontSize: '16px', color: 'var(--accent)' }} />
          Statistiques
        </div>
        {!editingStats ? (
          <button className="btn-secondary btn-sm" onClick={() => { setTempStats(stats); setEditingStats(true); }}>
            <Icon icon="mdi:pencil-outline" style={{ marginRight: '4px' }} /> Modifier
          </button>
        ) : (
          <div style={{ display: 'flex', gap: '8px' }}>
            <button className="btn-secondary btn-sm" onClick={() => { setEditingStats(false); setTempStats(stats); }}>
              <Icon icon="mdi:close" style={{ marginRight: '4px' }} /> Annuler
            </button>
            <button className="btn-primary btn-sm" onClick={handleSaveStats}>
              <Icon icon="mdi:check" style={{ marginRight: '4px' }} /> Sauvegarder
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
                <input type="text" value={stat.label} onChange={(e) => handleStatChange(index, 'label', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Valeur</label>
                <input type="text" value={stat.value} onChange={(e) => handleStatChange(index, 'value', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Icône</label>
                <input type="text" value={stat.icon} onChange={(e) => handleStatChange(index, 'icon', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Couleur</label>
                <select value={stat.color} onChange={(e) => handleStatChange(index, 'color', e.target.value as any)}>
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
            <Icon icon="mdi:plus" style={{ marginRight: '6px' }} /> Ajouter une statistique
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
      
      {/* General Info */}
      <div className="section-label" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
        <Icon icon="mdi:chart-pie-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
        Informations générales
      </div>
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(200px, 1fr))', gap: '16px', marginBottom: '28px' }}>
        <div className="input-group">
          <label>Taux de réussite</label>
          <input type="text" id="form_tauxReussite" defaultValue={formationData.tauxReussite || ''} />
        </div>
        <div className="input-group">
          <label>Élèves max / session</label>
          <input type="text" id="form_elevesMax" defaultValue={formationData.elevesMax || ''} />
        </div>
        <div className="input-group">
          <label>Pratique & projets</label>
          <input type="text" id="form_pratique" defaultValue={formationData.pratiqueProjets || ''} />
        </div>
        <div className="input-group">
          <label>Certifications</label>
          <input type="text" id="form_certifications" defaultValue={formationData.certifications || ''} />
        </div>
      </div>
      <button className="btn-primary" style={{ width: 'auto', padding: '10px 20px', marginBottom: '28px' }} onClick={handleSaveInfo}>
        <Icon icon="mdi:content-save-outline" style={{ marginRight: '6px' }} /> Sauvegarder
      </button>

      <div className="section-divider"></div>
      
      {/* Catalogue */}
      <div className="section-label" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
          <Icon icon="mdi:book-open-variant-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
          Catalogue des formations
        </div>
        {!editingCatalogue ? (
          <button className="btn-secondary btn-sm" onClick={() => { setTempCatalogue(catalogue); setEditingCatalogue(true); }}>
            <Icon icon="mdi:pencil-outline" style={{ marginRight: '4px' }} /> Modifier
          </button>
        ) : (
          <div style={{ display: 'flex', gap: '8px' }}>
            <button className="btn-secondary btn-sm" onClick={() => { setEditingCatalogue(false); setTempCatalogue(catalogue); }}>
              <Icon icon="mdi:close" style={{ marginRight: '4px' }} /> Annuler
            </button>
            <button className="btn-primary btn-sm" onClick={handleSaveCatalogue}>
              <Icon icon="mdi:check" style={{ marginRight: '4px' }} /> Sauvegarder
            </button>
          </div>
        )}
      </div>

      {editingCatalogue ? (
        <div className="card" style={{ marginBottom: '28px' }}>
          {tempCatalogue.map((formation: any, index: number) => (
            <div key={formation.id} style={{ display: 'grid', gridTemplateColumns: '2fr 1fr 1fr 1fr 1fr auto', gap: '12px', marginBottom: '16px', paddingBottom: '16px', borderBottom: index < tempCatalogue.length - 1 ? '1px solid var(--border)' : 'none' }}>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Titre</label>
                <input type="text" value={formation.titre} onChange={(e) => handleFormationChange(index, 'titre', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Niveau</label>
                <select value={formation.niveau || 'Débutant'} onChange={(e) => handleFormationChange(index, 'niveau', e.target.value)}>
                  <option value="Débutant">Débutant</option>
                  <option value="Initié">Initié</option>
                  <option value="Intermédiaire">Intermédiaire</option>
                  <option value="Avancé">Avancé</option>
                  <option value="Expert">Expert</option>
                </select>
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Durée</label>
                <input type="text" value={formation.duree} onChange={(e) => handleFormationChange(index, 'duree', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Prix</label>
                <input type="text" value={formation.prix} onChange={(e) => handleFormationChange(index, 'prix', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Places</label>
                <input type="text" value={formation.places} onChange={(e) => handleFormationChange(index, 'places', e.target.value)} />
              </div>
              <button className="btn-danger btn-sm" onClick={() => handleRemoveFormation(formation.id)} style={{ height: '42px', alignSelf: 'flex-end' }}>
                <Icon icon="mdi:trash-can-outline" />
              </button>
            </div>
          ))}
          <button className="btn-secondary" onClick={handleAddFormation} style={{ marginTop: '16px' }}>
            <Icon icon="mdi:plus" style={{ marginRight: '6px' }} /> Ajouter une formation
          </button>
        </div>
      ) : (
        <>
          {catalogue.length === 0 ? (
            <div className="empty-state">
              <Icon icon="mdi:book-open-variant-outline" style={{ fontSize: '48px', marginBottom: '16px' }} />
              <p>Aucune donnée</p>
            </div>
          ) : (
            <div className="table-responsive">
              <table className="admin-table">
                <thead>
                  <tr>
                    <th>Formation</th>
                    <th>Niveau</th>
                    <th>Durée</th>
                    <th>Prix</th>
                    <th>Places</th>
                  </tr>
                </thead>
                <tbody>
                  {catalogue.map((formation: any) => (
                    <tr key={formation.id}>
                      <td style={{ fontWeight: '500', color: 'var(--text-primary)' }}>{formation.titre}</td>
                      <td><span className="badge badge-blue">{formation.niveau}</span></td>
                      <td>{formation.duree}</td>
                      <td>{formation.prix}</td>
                      <td>{formation.places}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </>
      )}

      <div className="section-divider"></div>
      
      {/* Formateurs */}
      <div className="section-label" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
        <Icon icon="mdi:account-tie-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
        Formateurs
      </div>
      {formateurs.length === 0 ? (
        <div className="empty-state">
          <Icon icon="mdi:account-tie-outline" style={{ fontSize: '48px', marginBottom: '16px' }} />
          <p>Aucune donnée</p>
        </div>
      ) : (
        <div className="table-responsive">
          <table className="admin-table">
            <thead>
              <tr>
                <th>Formateur</th>
                <th>Spécialité</th>
                <th>Expérience</th>
              </tr>
            </thead>
            <tbody>
              {formateurs.map((formateur: any) => (
                <tr key={formateur.id}>
                  <td style={{ fontWeight: '500', color: 'var(--text-primary)' }}>{formateur.nom}</td>
                  <td>{formateur.specialite}</td>
                  <td>{formateur.experience}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
