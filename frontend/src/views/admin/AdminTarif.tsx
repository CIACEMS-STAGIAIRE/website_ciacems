import { useState, useEffect } from 'react';
import { Icon } from '@iconify-icon/react';
import '@/assets/styles/admin/admin-base.css';
import '@/assets/styles/admin/AdminTarif.css';
import { api } from '@/api';

interface AdminTarifProps {
  data: any;
  onSave: (data: any) => void;
}

export function AdminTarif({ data, onSave }: AdminTarifProps) {
  const [options, setOptions] = useState<any[]>([]);
  const [editingOptions, setEditingOptions] = useState(false);
  const [tempOptions, setTempOptions] = useState<any[]>([]);

  const [faq, setFaq] = useState<any[]>([]);
  const [editingFaq, setEditingFaq] = useState(false);
  const [tempFaq, setTempFaq] = useState<any[]>([]);

  const [offres, setOffres] = useState<any[]>([]);
  const [editingOffres, setEditingOffres] = useState(false);
  const [tempOffres, setTempOffres] = useState<any[]>([]);

  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    const fetchData = async () => {
      try {
        const [dbOptions, dbFaq, dbOffres] = await Promise.all([
          api.options.getAll(),
          api.faq.getAll(),
          api.offres.getAll()
        ]);
        
        setOptions(dbOptions.map((o: any) => ({
          id: o.id, titre: o.nom, description: o.description, prix: o.prix + '€', populaire: false
        })));
        
        setFaq(dbFaq.map((f: any) => ({
          id: f.id, question: f.question, reponse: f.reponse
        })));

        setOffres(dbOffres.map((o: any) => ({
          id: o.id, 
          nom: o.nom, 
          description: o.description || '', 
          prix: o.prix, 
          pagesMax: o.pagesMax || 0,
          designPerso: o.designPerso || false,
          responsive: o.responsive || false,
          ecommerce: o.ecommerce || false,
          cms: o.cms || false,
          animations: o.animations || false
        })));
      } catch (err) {
        console.error(err);
      } finally {
        setIsLoading(false);
      }
    };
    fetchData();
  }, []);

  const handleSaveOptions = async () => {
    const deleted = options.filter(o => !tempOptions.some(t => t.id === o.id));
    for (const d of deleted) if (d.id < 1000000000000) await api.options.delete(d.id);
    
    for (const t of tempOptions) {
      if (t.id > 1000000000000) {
        await api.options.create({ nom: t.titre, description: t.description, prix: parseFloat(t.prix) || 0 });
      } else {
        await api.options.update(t.id, { nom: t.titre, description: t.description, prix: parseFloat(t.prix) || 0 });
      }
    }
    const refreshed = await api.options.getAll();
    setOptions(refreshed.map((o: any) => ({ id: o.id, titre: o.nom, description: o.description, prix: o.prix + '€', populaire: false })));
    setEditingOptions(false);
  };

  const handleSaveFaq = async () => {
    const deleted = faq.filter(f => !tempFaq.some(t => t.id === f.id));
    for (const d of deleted) if (d.id < 1000000000000) await api.faq.delete(d.id);

    for (const t of tempFaq) {
      if (t.id > 1000000000000) {
        await api.faq.create({ question: t.question, reponse: t.reponse });
      } else {
        await api.faq.update(t.id, { question: t.question, reponse: t.reponse });
      }
    }
    const refreshed = await api.faq.getAll();
    setFaq(refreshed.map((f: any) => ({ id: f.id, question: f.question, reponse: f.reponse })));
    setEditingFaq(false);
  };

  const handleSaveOffres = async () => {
    const deleted = offres.filter(o => !tempOffres.some(t => t.id === o.id));
    for (const d of deleted) if (d.id < 1000000000000) await api.offres.delete(d.id);

    for (const t of tempOffres) {
      const payload = {
        nom: t.nom,
        description: t.description,
        prix: parseFloat(t.prix) || 0,
        pagesMax: parseInt(t.pagesMax) || 0,
        designPerso: t.designPerso,
        responsive: t.responsive,
        ecommerce: t.ecommerce,
        cms: t.cms,
        animations: t.animations
      };
      if (t.id > 1000000000000) {
        await api.offres.create(payload);
      } else {
        await api.offres.update(t.id, payload);
      }
    }
    const refreshed = await api.offres.getAll();
    setOffres(refreshed.map((o: any) => ({
      id: o.id, nom: o.nom, description: o.description || '', prix: o.prix, pagesMax: o.pagesMax || 0, designPerso: o.designPerso || false, responsive: o.responsive || false, ecommerce: o.ecommerce || false, cms: o.cms || false, animations: o.animations || false
    })));
    setEditingOffres(false);
  };

  const handleAddOption = () => setTempOptions([...tempOptions, { id: Date.now(), titre: 'Nouvelle option', description: 'Description', prix: '0€', populaire: false }]);
  const handleOptionChange = (index: number, field: string, value: string | boolean) => {
    const newOptions = [...tempOptions];
    newOptions[index] = { ...newOptions[index], [field]: value };
    setTempOptions(newOptions);
  };
  const handleRemoveOption = (id: number) => setTempOptions(tempOptions.filter((o: any) => o.id !== id));

  const handleAddFaq = () => setTempFaq([...tempFaq, { id: Date.now(), question: 'Nouvelle question', reponse: 'Réponse à la question' }]);
  const handleFaqChange = (index: number, field: string, value: string) => {
    const newFaq = [...tempFaq];
    newFaq[index] = { ...newFaq[index], [field]: value };
    setTempFaq(newFaq);
  };
  const handleRemoveFaq = (id: number) => setTempFaq(tempFaq.filter((item: any) => item.id !== id));

  const handleAddOffre = () => setTempOffres([...tempOffres, { id: Date.now(), nom: 'Nouvelle Offre', description: '', prix: 0, pagesMax: 1, designPerso: false, responsive: false, ecommerce: false, cms: false, animations: false }]);
  const handleOffreChange = (index: number, field: string, value: string | number | boolean) => {
    const newOffres = [...tempOffres];
    newOffres[index] = { ...newOffres[index], [field]: value };
    setTempOffres(newOffres);
  };
  const handleRemoveOffre = (id: number) => setTempOffres(tempOffres.filter((o: any) => o.id !== id));

  if (isLoading) return <div className="page-enter">Chargement...</div>;

  return (
    <div className="page-enter admin-tarif">
      {/* Formules de Tarif Section */}
      <div className="section-label" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
          <Icon icon="mdi:cash-register" style={{ fontSize: '16px', color: 'var(--accent)' }} />
          Formules de Tarif
        </div>
        {!editingOffres ? (
          <button className="btn-secondary btn-sm" onClick={() => { setTempOffres(offres); setEditingOffres(true); }}>
            <Icon icon="mdi:pencil-outline" style={{ marginRight: '4px' }} /> Modifier
          </button>
        ) : (
          <div style={{ display: 'flex', gap: '8px' }}>
            <button className="btn-secondary btn-sm" onClick={() => { setEditingOffres(false); setTempOffres(offres); }}>
              <Icon icon="mdi:close" style={{ marginRight: '4px' }} /> Annuler
            </button>
            <button className="btn-primary btn-sm" onClick={handleSaveOffres}>
              <Icon icon="mdi:check" style={{ marginRight: '4px' }} /> Sauvegarder
            </button>
          </div>
        )}
      </div>

      {editingOffres ? (
        <div className="card" style={{ marginBottom: '28px' }}>
          {tempOffres.map((offre: any, index: number) => (
            <div key={offre.id} style={{ display: 'grid', gridTemplateColumns: '1fr', gap: '12px', marginBottom: '16px', paddingBottom: '16px', borderBottom: index < tempOffres.length - 1 ? '1px solid var(--border)' : 'none' }}>
              <div style={{ display: 'grid', gridTemplateColumns: '1fr 2fr 1fr 1fr auto', gap: '12px' }}>
                <div className="input-group" style={{ marginBottom: 0 }}>
                  <label>Nom de l'offre</label>
                  <input type="text" value={offre.nom} onChange={(e) => handleOffreChange(index, 'nom', e.target.value)} />
                </div>
                <div className="input-group" style={{ marginBottom: 0 }}>
                  <label>Description</label>
                  <input type="text" value={offre.description} onChange={(e) => handleOffreChange(index, 'description', e.target.value)} />
                </div>
                <div className="input-group" style={{ marginBottom: 0 }}>
                  <label>Prix</label>
                  <input type="number" value={offre.prix} onChange={(e) => handleOffreChange(index, 'prix', e.target.value)} />
                </div>
                <div className="input-group" style={{ marginBottom: 0 }}>
                  <label>Pages Max</label>
                  <input type="number" value={offre.pagesMax} onChange={(e) => handleOffreChange(index, 'pagesMax', e.target.value)} />
                </div>
                <button className="btn-danger btn-sm" onClick={() => handleRemoveOffre(offre.id)} style={{ height: '42px', alignSelf: 'flex-end' }}>
                  <Icon icon="mdi:trash-can-outline" />
                </button>
              </div>
              <div style={{ display: 'flex', gap: '16px', flexWrap: 'wrap', marginTop: '8px' }}>
                <label style={{ display: 'flex', alignItems: 'center', gap: '4px', cursor: 'pointer', fontSize: '14px', color: 'var(--text-muted)' }}>
                  <input type="checkbox" checked={offre.designPerso} onChange={(e) => handleOffreChange(index, 'designPerso', e.target.checked)} /> Design Perso
                </label>
                <label style={{ display: 'flex', alignItems: 'center', gap: '4px', cursor: 'pointer', fontSize: '14px', color: 'var(--text-muted)' }}>
                  <input type="checkbox" checked={offre.responsive} onChange={(e) => handleOffreChange(index, 'responsive', e.target.checked)} /> Responsive
                </label>
                <label style={{ display: 'flex', alignItems: 'center', gap: '4px', cursor: 'pointer', fontSize: '14px', color: 'var(--text-muted)' }}>
                  <input type="checkbox" checked={offre.ecommerce} onChange={(e) => handleOffreChange(index, 'ecommerce', e.target.checked)} /> E-commerce
                </label>
                <label style={{ display: 'flex', alignItems: 'center', gap: '4px', cursor: 'pointer', fontSize: '14px', color: 'var(--text-muted)' }}>
                  <input type="checkbox" checked={offre.cms} onChange={(e) => handleOffreChange(index, 'cms', e.target.checked)} /> CMS
                </label>
                <label style={{ display: 'flex', alignItems: 'center', gap: '4px', cursor: 'pointer', fontSize: '14px', color: 'var(--text-muted)' }}>
                  <input type="checkbox" checked={offre.animations} onChange={(e) => handleOffreChange(index, 'animations', e.target.checked)} /> Animations
                </label>
              </div>
            </div>
          ))}
          <button className="btn-secondary" onClick={handleAddOffre} style={{ marginTop: '16px' }}>
            <Icon icon="mdi:plus" style={{ marginRight: '6px' }} /> Ajouter une offre
          </button>
        </div>
      ) : (
        <>
          {offres.length === 0 ? (
            <div className="empty-state">
              <Icon icon="mdi:cash-register" style={{ fontSize: '48px', marginBottom: '16px' }} />
              <p>Aucune offre définie</p>
            </div>
          ) : (
            <div className="table-responsive">
              <table className="admin-table">
                <thead>
                  <tr>
                    <th>Offre</th>
                    <th>Prix</th>
                    <th>Pages Max</th>
                    <th>Caractéristiques</th>
                  </tr>
                </thead>
                <tbody>
                  {offres.map((offre: any) => (
                    <tr key={offre.id}>
                      <td style={{ fontWeight: '500', color: 'var(--text-primary)' }}>{offre.nom}</td>
                      <td>{offre.prix}€</td>
                      <td>{offre.pagesMax}</td>
                      <td style={{ fontSize: '12px', color: 'var(--text-muted)' }}>
                        {[
                          offre.designPerso && 'Design Perso',
                          offre.responsive && 'Responsive',
                          offre.ecommerce && 'E-commerce',
                          offre.cms && 'CMS',
                          offre.animations && 'Animations'
                        ].filter(Boolean).join(', ')}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </>
      )}

      <div className="section-divider"></div>

      {/* Compléments Section */}
      <div className="section-label" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
          <Icon icon="mdi:tag-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
          Compléments à la carte
        </div>
        {!editingOptions ? (
          <button className="btn-secondary btn-sm" onClick={() => { setTempOptions(options); setEditingOptions(true); }}>
            <Icon icon="mdi:pencil-outline" style={{ marginRight: '4px' }} /> Modifier
          </button>
        ) : (
          <div style={{ display: 'flex', gap: '8px' }}>
            <button className="btn-secondary btn-sm" onClick={() => { setEditingOptions(false); setTempOptions(options); }}>
              <Icon icon="mdi:close" style={{ marginRight: '4px' }} /> Annuler
            </button>
            <button className="btn-primary btn-sm" onClick={handleSaveOptions}>
              <Icon icon="mdi:check" style={{ marginRight: '4px' }} /> Sauvegarder
            </button>
          </div>
        )}
      </div>

      {editingOptions ? (
        <div className="card" style={{ marginBottom: '28px' }}>
          {tempOptions.map((option: any, index: number) => (
            <div key={option.id} style={{ display: 'grid', gridTemplateColumns: '1fr 2fr 1fr auto auto', gap: '12px', marginBottom: '16px', paddingBottom: '16px', borderBottom: index < tempOptions.length - 1 ? '1px solid var(--border)' : 'none' }}>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Titre</label>
                <input type="text" value={option.titre} onChange={(e) => handleOptionChange(index, 'titre', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Description</label>
                <input type="text" value={option.description} onChange={(e) => handleOptionChange(index, 'description', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Prix</label>
                <input type="text" value={option.prix} onChange={(e) => handleOptionChange(index, 'prix', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Populaire</label>
                <select value={option.populaire ? 'true' : 'false'} onChange={(e) => handleOptionChange(index, 'populaire', e.target.value === 'true')}>
                  <option value="true">Oui</option>
                  <option value="false">Non</option>
                </select>
              </div>
              <button className="btn-danger btn-sm" onClick={() => handleRemoveOption(option.id)} style={{ height: '42px', alignSelf: 'flex-end' }}>
                <Icon icon="mdi:trash-can-outline" />
              </button>
            </div>
          ))}
          <button className="btn-secondary" onClick={handleAddOption} style={{ marginTop: '16px' }}>
            <Icon icon="mdi:plus" style={{ marginRight: '6px' }} /> Ajouter une option
          </button>
        </div>
      ) : (
        <>
          {options.length === 0 ? (
            <div className="empty-state">
              <Icon icon="mdi:tag-outline" style={{ fontSize: '48px', marginBottom: '16px' }} />
              <p>Aucune donnée</p>
            </div>
          ) : (
            <div className="table-responsive">
              <table className="admin-table">
                <thead>
                  <tr>
                    <th>Option</th>
                    <th>Description</th>
                    <th>Prix</th>
                    <th>Populaire</th>
                  </tr>
                </thead>
                <tbody>
                  {options.map((option: any) => (
                    <tr key={option.id}>
                      <td style={{ fontWeight: '500', color: 'var(--text-primary)' }}>{option.titre}</td>
                      <td>{option.description}</td>
                      <td>{option.prix}</td>
                      <td>
                        {option.populaire ? (
                          <span className="badge badge-green">Oui</span>
                        ) : (
                          <span className="badge badge-orange">Non</span>
                        )}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </>
      )}

      <div className="section-divider"></div>
      
      {/* FAQ Section */}
      <div className="section-label" style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
          <Icon icon="mdi:help-circle-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
          FAQ
        </div>
        {!editingFaq ? (
          <button className="btn-secondary btn-sm" onClick={() => { setTempFaq(faq); setEditingFaq(true); }}>
            <Icon icon="mdi:pencil-outline" style={{ marginRight: '4px' }} /> Modifier
          </button>
        ) : (
          <div style={{ display: 'flex', gap: '8px' }}>
            <button className="btn-secondary btn-sm" onClick={() => { setEditingFaq(false); setTempFaq(faq); }}>
              <Icon icon="mdi:close" style={{ marginRight: '4px' }} /> Annuler
            </button>
            <button className="btn-primary btn-sm" onClick={handleSaveFaq}>
              <Icon icon="mdi:check" style={{ marginRight: '4px' }} /> Sauvegarder
            </button>
          </div>
        )}
      </div>

      {editingFaq ? (
        <div className="card" style={{ marginBottom: '28px' }}>
          {tempFaq.map((item: any, index: number) => (
            <div key={item.id} style={{ display: 'grid', gridTemplateColumns: '1fr 2fr auto', gap: '12px', marginBottom: '16px', paddingBottom: '16px', borderBottom: index < tempFaq.length - 1 ? '1px solid var(--border)' : 'none' }}>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Question</label>
                <input type="text" value={item.question} onChange={(e) => handleFaqChange(index, 'question', e.target.value)} />
              </div>
              <div className="input-group" style={{ marginBottom: 0 }}>
                <label>Réponse</label>
                <input type="text" value={item.reponse} onChange={(e) => handleFaqChange(index, 'reponse', e.target.value)} />
              </div>
              <button className="btn-danger btn-sm" onClick={() => handleRemoveFaq(item.id)} style={{ height: '42px', alignSelf: 'flex-end' }}>
                <Icon icon="mdi:trash-can-outline" />
              </button>
            </div>
          ))}
          <button className="btn-secondary" onClick={handleAddFaq} style={{ marginTop: '16px' }}>
            <Icon icon="mdi:plus" style={{ marginRight: '6px' }} /> Ajouter une question
          </button>
        </div>
      ) : (
        <>
          {faq.length === 0 ? (
            <div className="empty-state">
              <Icon icon="mdi:help-circle-outline" style={{ fontSize: '48px', marginBottom: '16px' }} />
              <p>Aucune donnée</p>
            </div>
          ) : (
            <div className="table-responsive">
              <table className="admin-table">
                <thead>
                  <tr>
                    <th>Question</th>
                    <th>Réponse</th>
                  </tr>
                </thead>
                <tbody>
                  {faq.map((item: any) => (
                    <tr key={item.id}>
                      <td style={{ fontWeight: '500', color: 'var(--text-primary)' }}>{item.question}</td>
                      <td>{item.reponse}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </>
      )}
    </div>
  );
}
