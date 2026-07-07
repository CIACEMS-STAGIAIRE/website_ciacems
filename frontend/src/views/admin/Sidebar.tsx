import { useNavigate } from 'react-router-dom';
import { Icon } from '@iconify-icon/react';
import '@/assets/styles/admin/admin-base.css';
import '@/assets/styles/admin/Sidebar.css';

interface SidebarProps {
  currentPage: string;
  onPageChange: (page: string) => void;
  isOpen: boolean;
  onToggle: () => void;
  userRole: string;
}

export function Sidebar({ currentPage, onPageChange, isOpen, onToggle, userRole }: SidebarProps) {
  const navigate = useNavigate();

  const handleLogout = () => {
    localStorage.removeItem('admin_session');
    navigate('/admin/login');
  };

  const handlePageChange = (page: string) => {
    onPageChange(page);
    onToggle();
  };

  const showUsers = userRole === 'superadmin';

  return (
    <>
      <div className={`sidebar-overlay ${isOpen ? 'open' : ''}`} onClick={onToggle}></div>
      <aside className={`sidebar ${isOpen ? 'open' : ''}`}>
        <div className="sidebar-header">
          <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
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
              <Icon icon="mdi:shield-lock-outline" style={{ fontSize: '16px', color: 'var(--accent)' }} />
            </div>
            <div>
              <div style={{ fontFamily: "'Space Grotesk',sans-serif", fontWeight: '600', fontSize: '15px' }}>Admin Panel</div>
              <div style={{ fontSize: '11px', color: 'var(--text-muted)' }}>
                {userRole === 'superadmin' ? 'Super Admin' : 'Administrateur'}
              </div>
            </div>
          </div>
        </div>

        <nav className="sidebar-nav">
          <div className="nav-section-title">Général</div>
          <div 
            className={`nav-item ${currentPage === 'dashboard' ? 'active' : ''}`}
            onClick={() => handlePageChange('dashboard')}
          >
            <Icon icon="mdi:view-dashboard-outline" style={{ fontSize: '18px' }} /> Tableau de bord
          </div>

          {showUsers && (
            <>
              <div className="nav-section-title">Administration</div>
              <div 
                className={`nav-item ${currentPage === 'users' ? 'active' : ''}`}
                onClick={() => handlePageChange('users')}
              >
                <Icon icon="mdi:account-group-outline" style={{ fontSize: '18px' }} /> Utilisateurs
              </div>
            </>
          )}

          <div className="nav-section-title">Pages</div>
          <div 
            className={`nav-item ${currentPage === 'accueil' ? 'active' : ''}`}
            onClick={() => handlePageChange('accueil')}
          >
            <Icon icon="mdi:home-outline" style={{ fontSize: '18px' }} /> Accueil
          </div>
          <div 
            className={`nav-item ${currentPage === 'services' ? 'active' : ''}`}
            onClick={() => handlePageChange('services')}
          >
            <Icon icon="mdi:cog-outline" style={{ fontSize: '18px' }} /> Services
          </div>
          <div 
            className={`nav-item ${currentPage === 'realisations' ? 'active' : ''}`}
            onClick={() => handlePageChange('realisations')}
          >
            <Icon icon="mdi:briefcase-outline" style={{ fontSize: '18px' }} /> Réalisations
          </div>
          <div 
            className={`nav-item ${currentPage === 'tarif' ? 'active' : ''}`}
            onClick={() => handlePageChange('tarif')}
          >
            <Icon icon="mdi:tag-outline" style={{ fontSize: '18px' }} /> Tarif
          </div>
          <div 
            className={`nav-item ${currentPage === 'formation' ? 'active' : ''}`}
            onClick={() => handlePageChange('formation')}
          >
            <Icon icon="mdi:school-outline" style={{ fontSize: '18px' }} /> Formation
          </div>
        </nav>

        <div className="sidebar-footer">
          <div className="nav-item" onClick={handleLogout} style={{ color: 'var(--danger)' }}>
            <Icon icon="mdi:logout" style={{ fontSize: '18px' }} /> Déconnexion
          </div>
        </div>
      </aside>
    </>
  );
}
