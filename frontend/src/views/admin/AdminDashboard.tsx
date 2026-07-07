import { useState, useEffect } from 'react';
import { useNavigate } from 'react-router-dom';
import { Icon } from '@iconify-icon/react';
import { Sidebar } from './Sidebar';
import { AdminAccueil } from './AdminAccueil';
import { AdminServices } from './AdminServices';
import { AdminRealisations } from './AdminRealisations';
import { AdminTarif } from './AdminTarif';
import { AdminFormation } from './AdminFormation';
import '@/assets/styles/admin/admin-base.css';
import '@/assets/styles/admin/AdminDashboard.css';
import { api } from '@/api';

interface Stat {
  id: number;
  label: string;
  value: string;
  icon: string;
  color: 'green' | 'blue' | 'orange' | 'red';
}

interface AdminData {
  accueil: { stats: Stat[]; localisation: string; email: string; intervention: string; mission: any; carouselImages: any[]; partenaires: any[]; };
  services: { stats: Stat[]; services: any[]; stack: any[]; avantages: any[]; };
  realisations: { stats: Stat[]; projets: any[]; temoignages: any[]; };
  tarif: { options: any[]; faq: any[]; };
  formation: { stats: Stat[]; tauxReussite: string; elevesMax: string; pratiqueProjets: string; certifications: string; catalogue: any[]; formateurs: any[]; };
}

const DEFAULT_DATA: AdminData = {
  accueil: {
    stats: [
      { id: 1, label: 'Projets réalisés', value: '150+', icon: 'mdi:folder-open-outline', color: 'green' },
      { id: 2, label: 'Clients satisfaits', value: '98%', icon: 'mdi:emoticon-happy-outline', color: 'blue' },
      { id: 3, label: 'Années d\'expérience', value: '8', icon: 'mdi:clock-outline', color: 'orange' },
      { id: 4, label: 'Experts dédiés', value: '12', icon: 'mdi:account-group-outline', color: 'red' }
    ],
    localisation: 'Paris, France', email: 'contact@example.com', intervention: 'France entière',
    mission: { title: 'Une mission commence par une conversation.', description: 'Nous prenons le temps de comprendre vos besoins...', cta: 'Démarrer un projet' },
    carouselImages: [], partenaires: []
  },
  services: {
    stats: [
      { id: 1, label: 'Services actifs', value: '6', icon: 'mdi:cog-outline', color: 'green' },
      { id: 2, label: 'Technologies', value: '20+', icon: 'mdi:code-tags', color: 'blue' },
      { id: 3, label: 'Taux de satisfaction', value: '99%', icon: 'mdi:star-outline', color: 'orange' }
    ],
    services: [], stack: [], avantages: []
  },
  realisations: {
    stats: [
      { id: 1, label: 'Projets livrés', value: '47', icon: 'mdi:rocket-launch-outline', color: 'green' },
      { id: 2, label: 'Secteurs d\'activité', value: '12', icon: 'mdi:domain', color: 'blue' },
      { id: 3, label: 'Retours positifs', value: '100%', icon: 'mdi:thumb-up-outline', color: 'orange' }
    ],
    projets: [], temoignages: []
  },
  tarif: { options: [], faq: [] },
  formation: {
    stats: [
      { id: 1, label: 'Formations dispensées', value: '35', icon: 'mdi:presentation', color: 'green' },
      { id: 2, label: 'Élèves formés', value: '420+', icon: 'mdi:account-school-outline', color: 'blue' },
      { id: 3, label: 'Note moyenne', value: '4.8/5', icon: 'mdi:star-outline', color: 'orange' }
    ],
    tauxReussite: '94%', elevesMax: '12', pratiqueProjets: '70% pratique, 30% théorie', certifications: 'Certifiante (RNCP niveau 6)', catalogue: [], formateurs: []
  }
};

export function AdminDashboard() {
  const navigate = useNavigate();
  const [currentPage, setCurrentPage] = useState('dashboard');
  const [sidebarOpen, setSidebarOpen] = useState(false);
  const [currentUser, setCurrentUser] = useState<any>(null);
  const [data, setData] = useState<AdminData>(DEFAULT_DATA);
  const [accueilStats, setAccueilStats] = useState<Stat[]>([]);

  useEffect(() => {
    const session = localStorage.getItem('admin_session');
    if (!session) {
      navigate('/admin/login');
      return;
    }
    
    try {
      const s = JSON.parse(session);
      setCurrentUser(s);
      
      const storedData = localStorage.getItem('admin_data');
      if (storedData) {
        setData(JSON.parse(storedData));
      } else {
        localStorage.setItem('admin_data', JSON.stringify(DEFAULT_DATA));
      }

      // Fetch dashboard stats from API
      api.statistiques.getAll().then(dbStats => {
        const mapped = dbStats
          .filter((s: any) => s.page === 'ACCUEIL')
          .map((s: any) => ({ id: s.id, label: s.nom, value: s.chiffre, icon: 'mdi:chart-line', color: 'blue' as 'blue' }));
        setAccueilStats(mapped);
      }).catch(console.error);

    } catch (e) {
      navigate('/admin/login');
    }
  }, [navigate]);

  const saveData = (newData: AdminData) => {
    setData(newData);
    localStorage.setItem('admin_data', JSON.stringify(newData));
  };

  const getPageTitle = () => {
    const titles: Record<string, [string, string]> = {
      dashboard: ['Tableau de bord', 'Vue d\'ensemble du contenu'],
      users: ['Gestion des utilisateurs', 'Créer et gérer les comptes administrateurs'],
      accueil: ['Page d\'accueil', 'Modifier les sections de la page d\'accueil'],
      services: ['Page Services', 'Gérer les services et la stack technique'],
      realisations: ['Page Réalisations', 'Gérer le portfolio et les projets'],
      tarif: ['Page Tarif', 'Gérer les options et la FAQ'],
      formation: ['Page Formation', 'Gérer les formations et les statistiques']
    };
    return titles[currentPage] || [currentPage, ''];
  };

  const renderStatCard = (stat: Stat) => (
    <div key={stat.id} className={`stat-card ${stat.color}`}>
      <div className="stat-label">{stat.label}</div>
      <div className="stat-value">{stat.value}</div>
      <div className={`stat-icon ${stat.color}`}>
        <Icon icon={stat.icon} style={{ fontSize: '20px' }} />
      </div>
    </div>
  );

  const renderDashboard = () => (
    <div className="page-enter">
      <div className="dashboard-welcome mb-8">
        <h3 className="card-title text-2xl mb-2">Bienvenue sur le panneau d'administration</h3>
        <p className="max-w-2xl">
          Utilisez le menu de gauche pour naviguer entre les différentes sections du site.
          Vous pouvez modifier le contenu de chaque page, gérer les utilisateurs et consulter les statistiques.
        </p>
      </div>

      <div className="section-label">
        <Icon icon="mdi:chart-box-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
        Vue d'ensemble - Accueil
      </div>
      <div className="stat-grid">
        {accueilStats.length > 0 ? (
          accueilStats.map(renderStatCard)
        ) : (
          <div style={{ gridColumn: '1 / -1', textAlign: 'center', padding: '2rem', color: 'var(--text-muted)' }}>Aucune donnée</div>
        )}
      </div>
    </div>
  );

  const renderPage = () => {
    switch (currentPage) {
      case 'dashboard': return renderDashboard();
      case 'accueil': return <AdminAccueil data={data} onSave={saveData} />;
      case 'services': return <AdminServices data={data} onSave={saveData} />;
      case 'realisations': return <AdminRealisations data={data} onSave={saveData} />;
      case 'tarif': return <AdminTarif data={data} onSave={saveData} />;
      case 'formation': return <AdminFormation data={data} onSave={saveData} />;
      case 'users': return <div className="page-enter empty-state"><Icon icon="mdi:account-hard-hat" /><p>Gestion des utilisateurs - À implémenter</p></div>;
      default: return <div className="page-enter empty-state"><Icon icon="mdi:alert-circle-outline" /><p>Page non trouvée</p></div>;
    }
  };

  if (!currentUser) return null;

  const [pageTitle, pageSubtitle] = getPageTitle();

  return (
    <div className="admin-container">
      <div className="orb orb-1"></div>
      <div className="orb orb-2"></div>
      
      <div className="admin-layout">
        <Sidebar
          currentPage={currentPage}
          onPageChange={setCurrentPage}
          isOpen={sidebarOpen}
          onToggle={() => setSidebarOpen(!sidebarOpen)}
          userRole={currentUser.role}
        />

        <div className="main-content">
          <header className="topbar">
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
              <button className="hamburger" onClick={() => setSidebarOpen(!sidebarOpen)}>
                <Icon icon="mdi:menu" />
              </button>
              <div>
                <h2 style={{ fontSize: '18px', fontWeight: '600' }}>{pageTitle}</h2>
                <p style={{ fontSize: '12px', color: 'var(--text-muted)', marginTop: '2px' }}>{pageSubtitle}</p>
              </div>
            </div>
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
              <div style={{ textAlign: 'right' }}>
                <div style={{ fontSize: '14px', fontWeight: '500' }}>{currentUser.name}</div>
                <div style={{ fontSize: '11px', color: 'var(--text-muted)' }}>{currentUser.role}</div>
              </div>
              <div style={{ 
                width: '38px', 
                height: '38px',
                background: 'var(--accent-glow)',
                border: '1px solid rgba(0,230,138,0.2)',
                borderRadius: '10px',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center'
              }}>
                <Icon icon="mdi:account-outline" style={{ color: 'var(--accent)', fontSize: '18px' }} />
              </div>
            </div>
          </header>

          <div className="page-content">
            {renderPage()}
          </div>
        </div>
      </div>
    </div>
  );
}
