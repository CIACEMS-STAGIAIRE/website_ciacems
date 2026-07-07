import { Module } from '@nestjs/common';
import { AppController } from './app.controller';
import { AppService } from './app.service';
import { PrismaModule } from './prisma/prisma.module';
import { AuthModule } from './auth/auth.module';
import { StatistiquesModule } from './statistiques/statistiques.module';
import { TagsModule } from './tags/tags.module';
import { TechnologiesModule } from './technologies/technologies.module';
import { ServicesModule } from './services/services.module';
import { ProjetsModule } from './projets/projets.module';
import { FormationsModule } from './formations/formations.module';
import { OffresModule } from './offres/offres.module';
import { OptionsModule } from './options/options.module';
import { ContactMessagesModule } from './contact-messages/contact-messages.module';
import { FaqModule } from './faq/faq.module';

@Module({
  imports: [PrismaModule, AuthModule, StatistiquesModule, TagsModule, TechnologiesModule, ServicesModule, ProjetsModule, FormationsModule, OffresModule, OptionsModule, ContactMessagesModule, FaqModule],
  controllers: [AppController],
  providers: [AppService],
})
export class AppModule {}
