import { Module } from '@nestjs/common';
import { PrismaModule } from '../prisma/prisma.module';
import { TechnologiesService } from './technologies.service';
import { TechnologiesController } from './technologies.controller';

@Module({
  imports: [PrismaModule],
  controllers: [TechnologiesController],
  providers: [TechnologiesService],
})
export class TechnologiesModule {}
