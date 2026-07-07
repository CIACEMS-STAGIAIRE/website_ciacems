import { useState, useEffect } from 'react';
import { Icon } from '@iconify-icon/react';
import '@/assets/styles/admin/admin-base.css';
import '@/assets/styles/admin/AdminRealisations.css';
import { api } from '../../api';

interface Stat {
  id: number;
  label: string;
  value: string;
  icon: string;
  color: 'green' | 'blue' | 'orange' | 'red';
}

interface AdminRealisationsProps {
  data: any;
  onSave: (data: any) => void;
}

export function AdminRealisations({ data, onSave }: AdminRealisationsProps) {
  const realisationsData = data.realisations || {};
  
  const [stats, setStats] = useState<Stat[]>([]);
  const [projets, setProjets] = useState<any[]>([]);

  const [editingStats, setEditingStats] = useState(false);
  const [tempStats, setTempStats] = useState<Stat[]>([]);
  const [editingProjets, setEditingProjets] = useState(false);
  const [tempProjets, setTempProjets] = useState<any[]>([]);
  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    const fetchData = async () => {
      try {
        const [dbStats, dbProjets] = await Promise.all([
          api.statistiques.getAll(),
          api.projets.getAll(),
        ]);
        
        const mappedStats = dbStats
          .filter((s: any) => s.page === 'REALISATION')
          .map((s: any) => ({ id: s.id, label: s.nom, value: s.chiffre, icon: 'mdi:chart-line', color: 'blue' }));
        setStats(mappedStats);
        
        const mappedProjets = dbProjets.map((p: any) => ({
          id: p.id, titre: p.nom, categorie: p.type, description: p.description, client: p.descriptionBref || '', annee: '2024'
        }));
        setProjets(mappedProjets);
      } catch (err) {
        console.error(err);
      } finally {
        setIsLoading(false);
      }
    };
    fetchData();
  }, []);

  const handleSaveStats = async () => {
    const deleted = stats.filter(s => !tempStats.some(t => t.id === s.id));
    for (const d of deleted) if (d.id < 1000000000000) await api.statistiques.delete(d.id);
    
    for (const t of tempStats) {
      if (t.id > 1000000000000) {
        await api.statistiques.create({ nom: t.label, chiffre: t.value, page: 'REALISATION', ordre: 1 });
      } else {
        await api.statistiques.update(t.id, { nom: t.label, chiffre: t.value });
      }
    }
    const refreshed = await api.statistiques.getAll();
    setStats(refreshed.filter((s: any) => s.page === 'REALISATION').map((s: any) => ({ id: s.id, label: s.nom, value: s.chiffre, icon: 'mdi:chart-line', color: 'blue' })));
    setEditingStats(false);
  };

  const handleSaveProjets = async () => {
    const deleted = projets.filter(p => !tempProjets.some(t => t.id === p.id));
    for (const d of deleted) if (d.id < 1000000000000) await api.projets.delete(d.id);
    
    for (const t of tempProjets) {
      if (t.id > 1000000000000) {
        await api.projets.create({ nom: t.titre, type: 'WEB', description: t.description, descriptionBref: t.client });
      } else {
        await api.projets.update(t.id, { nom: t.titre, description: t.description, descriptionBref: t.client });
      }
    }
    const refreshed = await api.projets.getAll();
    setProjets(refreshed.map((p: any) => ({ id: p.id, titre: p.nom, categorie: p.type, description: p.description, client: p.descriptionBref || '', annee: '2024' })));
    setEditingProjets(false);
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

  const handleAddProjet = () => {
    setTempProjets([...tempProjets, {
      id: Date.now(), titre: 'Nouveau projet', categorie: 'Web', description: 'Description du projet', client: 'Client', annee: '2024'
    }]);
  };

  const handleProjetChange = (index: number, field: string, value: string) => {
    const newProjets = [...tempProjets];
    newProjets[index] = { ...newProjets[index], [field]: value };
    setTempProjets(newProjets);
  };

  const handleRemoveProjet = (id: number) => {
    setTempProjets(tempProjets.filter((projet: any) => projet.id !== id));
  };

  const temoignages = realisationsData.temoignages || [];

  if (isLoading) return <div className="page-enter">Chargement...</div>;

  return (
    <div className="page-enter admin-realisations">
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
      
      {/* Portfolio Section */}
      <div className="section-label" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
          <Icon icon="mdi:briefcase-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
          Portfolio des projets
        </div>
        {!editingProjets ? (
          <button className="btn-secondary btn-sm" onClick={() => { setTempProjets(projets); setEditingProjets(true); }}>
            <Icon icon="mdi:pencil-outline" style={{ marginRight: '4px' }} /> Modifier
          </button>
        ) : (
          <div style={{ display: 'flex', gap: '8px' }}>
            <button className="btn-secondary btn-sm" onClick={() => { setEditingProjets(false); setTempProjets(projets); }}>
              <Icon icon="mdi:close" style={{ marginRight: '4px' }} /> Annuler
            </button>
            <button className="btn-primary btn-sm" onClick={handleSaveProjets}>
              <Icon icon="mdi:check" style={{ marginRight: '4px' }} /> Sauvegarder
            </button>
          </div>
        )}
      </div>

      {editingProjets ? (
        <div className="card" style={{ marginBottom: '28px' }}>
          {tempProjets.map((projet: any, index: number) => (
            <div key={projet.id} style={{ display: 'grid', gridTemplateColumns: '1fr 1fr 2fr 1fr 1fr auto', gap: '12px', marginBottom: '16px', paddingBottom: '16px', borderBottom: index < tempProjets.length - 1 ? '1px solid var(--border)' : 'none' }}>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Titre</label>
                <input type="text" value={projet.titre} onChange={(e) => handleProjetChange(index, 'titre', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Catégorie</label>
                <input type="text" value={projet.categorie} onChange={(e) => handleProjetChange(index, 'categorie', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Description</label>
                <input type="text" value={projet.description} onChange={(e) => handleProjetChange(index, 'description', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Client</label>
                <input type="text" value={projet.client} onChange={(e) => handleProjetChange(index, 'client', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Année</label>
                <input type="text" value={projet.annee} onChange={(e) => handleProjetChange(index, 'annee', e.target.value)} />
              </div>
              <button className="btn-danger btn-sm" onClick={() => handleRemoveProjet(projet.id)} style={{ height: '42px', alignSelf: 'flex-end' }}>
                <Icon icon="mdi:trash-can-outline" />
              </button>
            </div>
          ))}
          <button className="btn-secondary" onClick={handleAddProjet} style={{ marginTop: '16px' }}>
            <Icon icon="mdi:plus" style={{ marginRight: '6px' }} /> Ajouter un projet
          </button>
        </div>
      ) : (
        <>
          {projets.length === 0 ? (
            <div className="empty-state">
              <Icon icon="mdi:briefcase-outline" style={{ fontSize: '48px', marginBottom: '16px' }} />
              <p>Aucune donnée</p>
            </div>
          ) : (
            <div className="table-responsive">
              <table className="admin-table">
                <thead>
                  <tr>
                    <th>Projet</th>
                    <th>Catégorie</th>
                    <th>Description</th>
                    <th>Client</th>
                    <th>Année</th>
                  </tr>
                </thead>
                <tbody>
                  {projets.map((projet: any) => (
                    <tr key={projet.id}>
                      <td style={{ fontWeight: '500', color: 'var(--text-primary)' }}>{projet.titre}</td>
                      <td><span className="badge badge-blue">{projet.categorie}</span></td>
                      <td>{projet.description}</td>
                      <td>{projet.client}</td>
                      <td>{projet.annee}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </>
      )}

      <div className="section-divider"></div>
      
      {/* Témoignages Section */}
      <div className="section-label" style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
        <Icon icon="mdi:comment-text-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
        Témoignages
      </div>
      {temoignages.length === 0 ? (
        <div className="empty-state">
          <Icon icon="mdi:comment-text-outline" style={{ fontSize: '48px', marginBottom: '16px' }} />
          <p>Aucune donnée</p>
        </div>
      ) : (
        <div className="table-responsive">
          <table className="admin-table">
            <thead>
              <tr>
                <th>Client</th>
                <th>Poste</th>
                <th>Témoignage</th>
                <th>Note</th>
              </tr>
            </thead>
            <tbody>
              {temoignages.map((temoignage: any) => (
                <tr key={temoignage.id}>
                  <td style={{ fontWeight: '500', color: 'var(--text-primary)' }}>{temoignage.nom}</td>
                  <td>{temoignage.poste}</td>
                  <td>{temoignage.texte}</td>
                  <td>
                    <span className="badge badge-orange">
                      <Icon icon="mdi:star" style={{ marginRight: '4px', fontSize: '14px' }} />
                      {temoignage.note}/5
                    </span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
