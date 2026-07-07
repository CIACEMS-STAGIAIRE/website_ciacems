import { Injectable } from '@nestjs/common';
import { CreateProjetDto } from './dto/create-projet.dto';
import { UpdateProjetDto } from './dto/update-projet.dto';
import { PrismaService } from '../prisma/prisma.service';

@Injectable()
export class ProjetsService {
  constructor(private readonly prisma: PrismaService) {}

  create(createProjetDto: CreateProjetDto) {
    const { tagIds, technologieIds, ...data } = createProjetDto;
    return this.prisma.projet.create({
      data: {
        ...data,
        tags: tagIds ? {
          create: tagIds.map(id => ({ tag: { connect: { id } } }))
        } : undefined,
        technologies: technologieIds ? {
          create: technologieIds.map(id => ({ technologie: { connect: { id } } }))
        } : undefined,
      },
      include: { tags: { include: { tag: true } }, technologies: { include: { technologie: true } } },
    });
  }

  findAll() {
    return this.prisma.projet.findMany({
      include: { tags: { include: { tag: true } }, technologies: { include: { technologie: true } } },
    });
  }

  findOne(id: number) {
    return this.prisma.projet.findUnique({
      where: { id },
      include: { tags: { include: { tag: true } }, technologies: { include: { technologie: true } } },
    });
  }

  update(id: number, updateProjetDto: UpdateProjetDto) {
    const { tagIds, technologieIds, ...data } = updateProjetDto;
    return this.prisma.projet.update({
      where: { id },
      data: {
        ...data,
        tags: tagIds ? {
          deleteMany: {},
          create: tagIds.map(id => ({ tag: { connect: { id } } }))
        } : undefined,
        technologies: technologieIds ? {
          deleteMany: {},
          create: technologieIds.map(id => ({ technologie: { connect: { id } } }))
        } : undefined,
      },
      include: { tags: { include: { tag: true } }, technologies: { include: { technologie: true } } },
    });
  }

  remove(id: number) {
    return this.prisma.projet.delete({
      where: { id },
    });
  }
}
