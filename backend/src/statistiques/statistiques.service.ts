import { Injectable } from '@nestjs/common';
import { CreateStatistiqueDto } from './dto/create-statistique.dto';
import { UpdateStatistiqueDto } from './dto/update-statistique.dto';
import { PrismaService } from '../prisma/prisma.service';

@Injectable()
export class StatistiquesService {
  constructor(private readonly prisma: PrismaService) {}

  create(createStatistiqueDto: CreateStatistiqueDto) {
    return this.prisma.statistique.create({
      data: createStatistiqueDto,
    });
  }

  findAll() {
    return this.prisma.statistique.findMany({
      orderBy: { ordre: 'asc' },
    });
  }

  findOne(id: number) {
    return this.prisma.statistique.findUnique({
      where: { id },
    });
  }

  update(id: number, updateStatistiqueDto: UpdateStatistiqueDto) {
    return this.prisma.statistique.update({
      where: { id },
      data: updateStatistiqueDto,
    });
  }

  remove(id: number) {
    return this.prisma.statistique.delete({
      where: { id },
    });
  }
}
