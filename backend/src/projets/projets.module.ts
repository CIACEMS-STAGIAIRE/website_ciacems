import { Module } from '@nestjs/common';
import { PrismaModule } from '../prisma/prisma.module';
import { ProjetsService } from './projets.service';
import { ProjetsController } from './projets.controller';

@Module({
  imports: [PrismaModule],
  controllers: [ProjetsController],
  providers: [ProjetsService],
})
export class ProjetsModule {}
