import { apiClient } from './client';

export const api = {
  statistiques: {
    getAll: () => apiClient.get('/statistiques').then(res => res.data),
    getOne: (id: number) => apiClient.get(`/statistiques/${id}`).then(res => res.data),
    create: (data: any) => apiClient.post('/statistiques', data).then(res => res.data),
    update: (id: number, data: any) => apiClient.patch(`/statistiques/${id}`, data).then(res => res.data),
    delete: (id: number) => apiClient.delete(`/statistiques/${id}`).then(res => res.data),
  },
  tags: {
    getAll: () => apiClient.get('/tags').then(res => res.data),
    getOne: (id: number) => apiClient.get(`/tags/${id}`).then(res => res.data),
    create: (data: any) => apiClient.post('/tags', data).then(res => res.data),
    update: (id: number, data: any) => apiClient.patch(`/tags/${id}`, data).then(res => res.data),
    delete: (id: number) => apiClient.delete(`/tags/${id}`).then(res => res.data),
  },
  technologies: {
    getAll: () => apiClient.get('/technologies').then(res => res.data),
    getOne: (id: number) => apiClient.get(`/technologies/${id}`).then(res => res.data),
    create: (data: any) => apiClient.post('/technologies', data).then(res => res.data),
    update: (id: number, data: any) => apiClient.patch(`/technologies/${id}`, data).then(res => res.data),
    delete: (id: number) => apiClient.delete(`/technologies/${id}`).then(res => res.data),
  },
  services: {
    getAll: () => apiClient.get('/services').then(res => res.data),
    getOne: (id: number) => apiClient.get(`/services/${id}`).then(res => res.data),
    create: (data: any) => apiClient.post('/services', data).then(res => res.data),
    update: (id: number, data: any) => apiClient.patch(`/services/${id}`, data).then(res => res.data),
    delete: (id: number) => apiClient.delete(`/services/${id}`).then(res => res.data),
  },
  projets: {
    getAll: () => apiClient.get('/projets').then(res => res.data),
    getOne: (id: number) => apiClient.get(`/projets/${id}`).then(res => res.data),
    create: (data: any) => apiClient.post('/projets', data).then(res => res.data),
    update: (id: number, data: any) => apiClient.patch(`/projets/${id}`, data).then(res => res.data),
    delete: (id: number) => apiClient.delete(`/projets/${id}`).then(res => res.data),
  },
  formations: {
    getAll: () => apiClient.get('/formations').then(res => res.data),
    getOne: (id: number) => apiClient.get(`/formations/${id}`).then(res => res.data),
    create: (data: any) => apiClient.post('/formations', data).then(res => res.data),
    update: (id: number, data: any) => apiClient.patch(`/formations/${id}`, data).then(res => res.data),
    delete: (id: number) => apiClient.delete(`/formations/${id}`).then(res => res.data),
  },
  offres: {
    getAll: () => apiClient.get('/offres').then(res => res.data),
    getOne: (id: number) => apiClient.get(`/offres/${id}`).then(res => res.data),
    create: (data: any) => apiClient.post('/offres', data).then(res => res.data),
    update: (id: number, data: any) => apiClient.patch(`/offres/${id}`, data).then(res => res.data),
    delete: (id: number) => apiClient.delete(`/offres/${id}`).then(res => res.data),
  },
  options: {
    getAll: () => apiClient.get('/options').then(res => res.data),
    getOne: (id: number) => apiClient.get(`/options/${id}`).then(res => res.data),
    create: (data: any) => apiClient.post('/options', data).then(res => res.data),
    update: (id: number, data: any) => apiClient.patch(`/options/${id}`, data).then(res => res.data),
    delete: (id: number) => apiClient.delete(`/options/${id}`).then(res => res.data),
  },
  contactMessages: {
    getAll: () => apiClient.get('/contact-messages').then(res => res.data),
    getOne: (id: number) => apiClient.get(`/contact-messages/${id}`).then(res => res.data),
    create: (data: any) => apiClient.post('/contact-messages', data).then(res => res.data),
    update: (id: number, data: any) => apiClient.patch(`/contact-messages/${id}`, data).then(res => res.data),
    delete: (id: number) => apiClient.delete(`/contact-messages/${id}`).then(res => res.data),
  },
  faq: {
    getAll: () => apiClient.get('/faq').then(res => res.data),
    getOne: (id: number) => apiClient.get(`/faq/${id}`).then(res => res.data),
    create: (data: any) => apiClient.post('/faq', data).then(res => res.data),
    update: (id: number, data: any) => apiClient.patch(`/faq/${id}`, data).then(res => res.data),
    delete: (id: number) => apiClient.delete(`/faq/${id}`).then(res => res.data),
  }
};
