import { useState, useEffect } from 'react';
import { Icon } from '@iconify-icon/react';
import '@/assets/styles/admin/admin-base.css';
import '@/assets/styles/admin/AdminServices.css';
import { api } from '@/api';

interface Stat {
  id: number;
  label: string;
  value: string;
  icon: string;
  color: 'green' | 'blue' | 'orange' | 'red';
}

interface AdminServicesProps {
  data: any;
  onSave: (data: any) => void;
}

export function AdminServices({ data, onSave }: AdminServicesProps) {
  const servicesData = data.services || {};
  
  const [services, setServices] = useState<any[]>([]);
  const [stack, setStack] = useState<any[]>([]);

  const [editingServices, setEditingServices] = useState(false);
  const [tempServices, setTempServices] = useState<any[]>([]);
  const [editingStack, setEditingStack] = useState(false);
  const [tempStack, setTempStack] = useState<any[]>([]);
  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    const fetchData = async () => {
      try {
        const [dbServices, dbTechs] = await Promise.all([
          api.services.getAll(),
          api.technologies.getAll()
        ]);
        
        const mappedServices = dbServices.map((s: any) => ({
          id: s.id, title: s.nom, description: s.description, prix: s.prixIndicatif ? s.prixIndicatif + '€' : 'Sur devis'
        }));
        setServices(mappedServices);
        
        const mappedTechs = dbTechs.map((t: any) => ({
          id: t.id, name: t.nom, category: 'Tech'
        }));
        setStack(mappedTechs);
      } catch (err) {
        console.error("Erreur lors du chargement des données AdminServices", err);
      } finally {
        setIsLoading(false);
      }
    };
    fetchData();
  }, []);

  const handleSaveServices = async () => {
    const deleted = services.filter(s => !tempServices.some(t => t.id === s.id));
    for (const d of deleted) if (d.id < 1000000000000) await api.services.delete(d.id);
    
    for (const t of tempServices) {
      if (t.id > 1000000000000) {
        await api.services.create({ nom: t.title, description: t.description, prixIndicatif: parseFloat(t.prix) || 0 });
      } else {
        await api.services.update(t.id, { nom: t.title, description: t.description, prixIndicatif: parseFloat(t.prix) || 0 });
      }
    }
    const refreshed = await api.services.getAll();
    setServices(refreshed.map((s: any) => ({ id: s.id, title: s.nom, description: s.description, prix: s.prixIndicatif ? s.prixIndicatif + '€' : 'Sur devis' })));
    setEditingServices(false);
  };

  const handleSaveStack = async () => {
    const deleted = stack.filter(s => !tempStack.some(t => t.id === s.id));
    for (const d of deleted) if (d.id < 1000000000000) await api.technologies.delete(d.id);
    
    for (const t of tempStack) {
      if (t.id > 1000000000000) {
        await api.technologies.create({ nom: t.name, iconImage: 'lucide:code' });
      } else {
        await api.technologies.update(t.id, { nom: t.name });
      }
    }
    const refreshed = await api.technologies.getAll();
    setStack(refreshed.map((t: any) => ({ id: t.id, name: t.nom, category: 'Tech' })));
    setEditingStack(false);
  };

  const handleAddService = () => {
    setTempServices([...tempServices, { id: Date.now(), title: 'Nouveau service', description: 'Description du service', prix: '0€' }]);
  };

  const handleServiceChange = (index: number, field: string, value: string) => {
    const newServices = [...tempServices];
    newServices[index] = { ...newServices[index], [field]: value };
    setTempServices(newServices);
  };

  const handleRemoveService = (id: number) => {
    setTempServices(tempServices.filter((service: any) => service.id !== id));
  };

  const handleAddTech = () => {
    setTempStack([...tempStack, { id: Date.now(), name: 'Nouvelle technologie', category: 'Frontend' }]);
  };

  const handleTechChange = (index: number, field: string, value: string) => {
    const newStack = [...tempStack];
    newStack[index] = { ...newStack[index], [field]: value };
    setTempStack(newStack);
  };

  const handleRemoveTech = (id: number) => {
    setTempStack(tempStack.filter((tech: any) => tech.id !== id));
  };

  const avantages = servicesData.avantages || [];

  if (isLoading) return <div className="page-enter">Chargement...</div>;

  return (
    <div className="page-enter admin-services">


      <div className="section-divider"></div>
      
      {/* Services Section */}
      <div className="section-label" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
          <Icon icon="mdi:cog-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
          Services
        </div>
        {!editingServices ? (
          <button className="btn-secondary btn-sm" onClick={() => { setTempServices(services); setEditingServices(true); }}>
            <Icon icon="mdi:pencil-outline" style={{ marginRight: '4px' }} /> Modifier
          </button>
        ) : (
          <div style={{ display: 'flex', gap: '8px' }}>
            <button className="btn-secondary btn-sm" onClick={() => { setEditingServices(false); setTempServices(services); }}>
              <Icon icon="mdi:close" style={{ marginRight: '4px' }} /> Annuler
            </button>
            <button className="btn-primary btn-sm" onClick={handleSaveServices}>
              <Icon icon="mdi:check" style={{ marginRight: '4px' }} /> Sauvegarder
            </button>
          </div>
        )}
      </div>

      {editingServices ? (
        <div className="card" style={{ marginBottom: '28px' }}>
          {tempServices.map((service: any, index: number) => (
            <div key={service.id} style={{ display: 'grid', gridTemplateColumns: '1fr 2fr 1fr auto', gap: '12px', marginBottom: '16px', paddingBottom: '16px', borderBottom: index < tempServices.length - 1 ? '1px solid var(--border)' : 'none' }}>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Titre</label>
                <input type="text" value={service.title} onChange={(e) => handleServiceChange(index, 'title', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Description</label>
                <input type="text" value={service.description} onChange={(e) => handleServiceChange(index, 'description', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Prix</label>
                <input type="text" value={service.prix} onChange={(e) => handleServiceChange(index, 'prix', e.target.value)} />
              </div>
              <button className="btn-danger btn-sm" onClick={() => handleRemoveService(service.id)} style={{ height: '42px', alignSelf: 'flex-end' }}>
                <Icon icon="mdi:trash-can-outline" />
              </button>
            </div>
          ))}
          <button className="btn-secondary" onClick={handleAddService} style={{ marginTop: '16px' }}>
            <Icon icon="mdi:plus" style={{ marginRight: '6px' }} /> Ajouter un service
          </button>
        </div>
      ) : (
        <>
          {services.length === 0 ? (
            <div className="empty-state">
              <Icon icon="mdi:cog-outline" style={{ fontSize: '48px', marginBottom: '16px' }} />
              <p>Aucune donnée</p>
            </div>
          ) : (
            <div className="table-responsive">
              <table className="admin-table">
                <thead>
                  <tr>
                    <th>Service</th>
                    <th>Description</th>
                    <th>Prix</th>
                  </tr>
                </thead>
                <tbody>
                  {services.map((service: any) => (
                    <tr key={service.id}>
                      <td style={{ fontWeight: '500', color: 'var(--text-primary)' }}>{service.title}</td>
                      <td>{service.description}</td>
                      <td><span className="badge badge-green">{service.prix}</span></td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </>
      )}

      <div className="section-divider"></div>
      
      {/* Avantages Section */}
      <div className="section-label">
        <Icon icon="mdi:star-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
        Avantages
      </div>
      {avantages.length === 0 ? (
        <div className="empty-state">
          <Icon icon="mdi:star-outline" style={{ fontSize: '48px', marginBottom: '16px' }} />
          <p>Aucune donnée</p>
        </div>
      ) : (
        <div className="table-responsive">
          <table className="admin-table">
            <thead>
              <tr>
                <th>Avantage</th>
                <th>Description</th>
              </tr>
            </thead>
            <tbody>
              {avantages.map((avantage: any) => (
                <tr key={avantage.id}>
                  <td style={{ fontWeight: '500', color: 'var(--text-primary)' }}>{avantage.titre}</td>
                  <td>{avantage.description}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      <div className="section-divider"></div>
      
      {/* Stack Section */}
      <div className="section-label" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
          <Icon icon="mdi:layers-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
          Stack Technique
        </div>
        {!editingStack ? (
          <button className="btn-secondary btn-sm" onClick={() => { setTempStack(stack); setEditingStack(true); }}>
            <Icon icon="mdi:pencil-outline" style={{ marginRight: '4px' }} /> Modifier
          </button>
        ) : (
          <div style={{ display: 'flex', gap: '8px' }}>
            <button className="btn-secondary btn-sm" onClick={() => { setEditingStack(false); setTempStack(stack); }}>
              <Icon icon="mdi:close" style={{ marginRight: '4px' }} /> Annuler
            </button>
            <button className="btn-primary btn-sm" onClick={handleSaveStack}>
              <Icon icon="mdi:check" style={{ marginRight: '4px' }} /> Sauvegarder
            </button>
          </div>
        )}
      </div>

      {editingStack ? (
        <div className="card" style={{ marginBottom: '28px' }}>
          {tempStack.map((tech: any, index: number) => (
            <div key={tech.id} style={{ display: 'grid', gridTemplateColumns: '1fr 1fr auto', gap: '12px', marginBottom: '16px', paddingBottom: '16px', borderBottom: index < tempStack.length - 1 ? '1px solid var(--border)' : 'none' }}>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Nom</label>
                <input type="text" value={tech.name} onChange={(e) => handleTechChange(index, 'name', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Catégorie</label>
                <input type="text" value={tech.category} onChange={(e) => handleTechChange(index, 'category', e.target.value)} />
              </div>
              <button className="btn-danger btn-sm" onClick={() => handleRemoveTech(tech.id)} style={{ height: '42px', alignSelf: 'flex-end' }}>
                <Icon icon="mdi:trash-can-outline" />
              </button>
            </div>
          ))}
          <button className="btn-secondary" onClick={handleAddTech} style={{ marginTop: '16px' }}>
            <Icon icon="mdi:plus" style={{ marginRight: '6px' }} /> Ajouter une technologie
          </button>
        </div>
      ) : (
        <>
          {stack.length === 0 ? (
            <div className="empty-state">
              <Icon icon="mdi:code-tags" style={{ fontSize: '48px', marginBottom: '16px' }} />
              <p>Aucune donnée</p>
            </div>
          ) : (
            <div style={{ display: 'flex', flexWrap: 'wrap', gap: '8px', marginBottom: '28px' }}>
              {stack.map((tech: any) => (
                <div key={tech.id} className="tag-chip">
                  {tech.name}{' '}
                  <span className="badge badge-green" style={{ fontSize: '10px', padding: '2px 6px' }}>
                    {tech.category}
                  </span>
                </div>
              ))}
            </div>
          )}
        </>
      )}
    </div>
  );
}
