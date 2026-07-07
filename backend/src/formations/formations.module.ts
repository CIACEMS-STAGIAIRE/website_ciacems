import { Module } from '@nestjs/common';
import { PrismaModule } from '../prisma/prisma.module';
import { FormationsService } from './formations.service';
import { FormationsController } from './formations.controller';

@Module({
  imports: [PrismaModule],
  controllers: [FormationsController],
  providers: [FormationsService],
})
export class FormationsModule {}
