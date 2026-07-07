import { Injectable } from '@nestjs/common';
import { CreateFormationDto } from './dto/create-formation.dto';
import { UpdateFormationDto } from './dto/update-formation.dto';
import { PrismaService } from '../prisma/prisma.service';

@Injectable()
export class FormationsService {
  constructor(private readonly prisma: PrismaService) {}

  create(createFormationDto: CreateFormationDto) {
    const { tagIds, technologieIds, ...data } = createFormationDto;
    return this.prisma.formation.create({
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
    return this.prisma.formation.findMany({
      include: { tags: { include: { tag: true } }, technologies: { include: { technologie: true } } },
    });
  }

  findOne(id: number) {
    return this.prisma.formation.findUnique({
      where: { id },
      include: { tags: { include: { tag: true } }, technologies: { include: { technologie: true } } },
    });
  }

  update(id: number, updateFormationDto: UpdateFormationDto) {
    const { tagIds, technologieIds, ...data } = updateFormationDto;
    return this.prisma.formation.update({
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
    return this.prisma.formation.delete({
      where: { id },
    });
  }
}
