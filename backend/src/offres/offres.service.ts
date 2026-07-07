import { Injectable } from '@nestjs/common';
import { CreateOffreDto } from './dto/create-offre.dto';
import { UpdateOffreDto } from './dto/update-offre.dto';
import { PrismaService } from '../prisma/prisma.service';

@Injectable()
export class OffresService {
  constructor(private readonly prisma: PrismaService) {}

  create(createOffreDto: CreateOffreDto) {
    const { optionIds, ...data } = createOffreDto;
    return this.prisma.offre.create({
      data: {
        ...data,
        options: optionIds ? {
          create: optionIds.map(id => ({ option: { connect: { id } } }))
        } : undefined,
      },
      include: { options: { include: { option: true } } },
    });
  }

  findAll() {
    return this.prisma.offre.findMany({
      include: { options: { include: { option: true } } },
    });
  }

  findOne(id: number) {
    return this.prisma.offre.findUnique({
      where: { id },
      include: { options: { include: { option: true } } },
    });
  }

  update(id: number, updateOffreDto: UpdateOffreDto) {
    const { optionIds, ...data } = updateOffreDto;
    return this.prisma.offre.update({
      where: { id },
      data: {
        ...data,
        options: optionIds ? {
          deleteMany: {},
          create: optionIds.map(id => ({ option: { connect: { id } } }))
        } : undefined,
      },
      include: { options: { include: { option: true } } },
    });
  }

  remove(id: number) {
    return this.prisma.offre.delete({
      where: { id },
    });
  }
}
