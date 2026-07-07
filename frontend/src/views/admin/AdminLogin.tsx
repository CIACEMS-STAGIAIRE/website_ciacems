import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { Icon } from '@iconify-icon/react';
import axios from 'axios';
import '@/assets/styles/admin/admin-base.css';
import '@/assets/styles/admin/AdminLogin.css';

// interface User {
//   id: number;
//   username: string;
//   password: string;
//   role: string;
//   name: string;
//   createdAt: string;
// }

// const DEFAULT_USERS: User[] = [
//   { id: 1, username: 'superadmin', password: 'admin123', role: 'superadmin', name: 'Super Administrateur', createdAt: '2024-01-01' }
// ];

export function AdminLogin() {
  const [username, setUsername] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const navigate = useNavigate();

  const handleLogin = async (e: React.FormEvent) => {
    e.preventDefault();
    setError('');
    
    if (!username || !password) {
      setError('Veuillez remplir tous les champs.');
      return;
    }

    try {
      // Le backend attend "email" et "password"
      const response = await axios.post('http://localhost:3000/auth/login', {
        email: username,
        password: password
      });

      const { access_token, user } = response.data;
      
      // Sauvegarde du token et des informations de session
      localStorage.setItem('admin_token', access_token);
      localStorage.setItem('admin_session', JSON.stringify({
        id: user.id,
        username: user.email,
        role: user.role,
        name: user.prenoms + ' ' + user.nom
      }));

      navigate('/admin/dashboard');
    } catch (err: any) {
      setError(
        err.response?.data?.message === 'Identifiants invalides'
          ? 'Email ou mot de passe incorrect.'
          : 'Erreur de connexion au serveur.'
      );
    }
  };

  return (
    <div className="admin-container">
      <div className="orb orb-1"></div>
      <div className="orb orb-2"></div>
      
      <div className="login-page">
        <div className="login-bg"></div>
        <div className="login-grid"></div>
        <div className="login-card">
          <div style={{ textAlign: 'center', marginBottom: '32px' }}>
            <div style={{ 
              width: '52px', 
              height: '52px', 
              margin: '0 auto 16px',
              background: 'var(--accent-glow)',
              border: '1px solid rgba(0, 100, 230, 0.2)',
              borderRadius: '14px',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center'
            }}>
              <Icon icon="mdi:shield-lock-outline" style={{ fontSize: '22px', color: 'var(--accent)' }} />
            </div>
            <h1 style={{ fontSize: '24px', fontWeight: '700', marginBottom: '6px' }}>Administration</h1>
            <p style={{ fontSize: '14px', color: 'var(--text-muted)' }}>Connectez-vous pour accéder au panneau</p>
          </div>
          
          <form onSubmit={handleLogin}>
            <div className="input-group">
              <label>Identifiant</label>
              <input 
                type="text" 
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                placeholder="Nom d'utilisateur" 
                autoComplete="off"
              />
            </div>
            <div className="input-group">
              <label>Mot de passe</label>
              <input 
                type="password" 
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                placeholder="Mot de passe"
              />
            </div>
            
            {error && (
              <div style={{ 
                display: 'block',
                padding: '10px 14px',
                background: 'var(--danger-dim)',
                border: '1px solid rgba(255,77,106,0.2)',
                borderRadius: '8px',
                marginBottom: '16px',
                fontSize: '13px',
                color: 'var(--danger)'
              }}>
                <Icon icon="mdi:alert-circle" style={{ marginRight: '6px' }} />
                {error}
              </div>
            )}
            
            <button type="submit" className="btn-primary">
              <Icon icon="mdi:login" style={{ marginRight: '8px' }} />
              Se connecter
            </button>
          </form>
          
          <p style={{ textAlign: 'center', marginTop: '20px', fontSize: '12px', color: 'var(--text-muted)' }}>
            Entrez n'importe quel identifiant et mot de passe pour accéder au panneau.
          </p>
        </div>
      </div>
    </div>
  );
}

// function getUsers(): User[] {
//   const stored = localStorage.getItem('admin_users');
//   if (!stored) {
//     localStorage.setItem('admin_users', JSON.stringify(DEFAULT_USERS));
//     return DEFAULT_USERS;
//   }
//   return JSON.parse(stored);
// }