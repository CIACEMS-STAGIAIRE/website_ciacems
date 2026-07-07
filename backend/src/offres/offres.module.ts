import { Module } from '@nestjs/common';
import { PrismaModule } from '../prisma/prisma.module';
import { OffresService } from './offres.service';
import { OffresController } from './offres.controller';

@Module({
  imports: [PrismaModule],
  controllers: [OffresController],
  providers: [OffresService],
})
export class OffresModule {}
