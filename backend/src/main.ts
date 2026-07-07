import { NestFactory } from '@nestjs/core';
import { AppModule } from './app.module';

async function bootstrap() {
  // Configuration de l'application NestJS
  const app = await NestFactory.create(AppModule);

  // ✅ Autoriser toutes les origines (pour le développement)
  // En production, limitez aux domaines de votre frontend
  app.enableCors({
    origin: true, // ou ["http://localhost:5173", "https://votre-domaine.com"]
    credentials: true, // Si vous utilisez des cookies ou authorization headers
  });

  // ✅ Démarrer le serveur
  const PORT = process.env.PORT ?? 3000;
  await app.listen(PORT);

  console.log(`🚀 Application démarrée sur http://localhost:${PORT}`);
}
bootstrap();
